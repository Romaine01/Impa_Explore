use chrono::{DateTime, Duration, FixedOffset, NaiveDate, NaiveDateTime, NaiveTime, Utc};
use mongodb::bson::{Bson, DateTime as BsonDateTime, Document, doc};
use mongodb::options::IndexOptions;
use mongodb::{ClientSession, Database, IndexModel};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::services::{mongo, notifications};

const DEFAULT_PENDING_HOURS: i64 = 24;
const DEFAULT_PAYMENT_HOURS: i64 = 48;

pub(crate) fn database_error(error: mongodb::error::Error) -> laravel::Error {
    if error.to_string().contains("E11000") || error.contains_label("TransientTransactionError") {
        laravel::abort(409)
    } else {
        tracing::error!(%error, "Booking database operation failed");
        laravel::abort(503)
    }
}

pub(crate) fn invalid() -> laravel::Error {
    laravel::abort(422)
}
pub(crate) fn conflict() -> laravel::Error {
    laravel::abort(409)
}
pub(crate) fn now() -> BsonDateTime {
    BsonDateTime::now()
}
pub(crate) fn new_id() -> String {
    mongodb::bson::oid::ObjectId::new().to_hex()
}
pub(crate) fn hours(name: &str, default: i64) -> i64 {
    std::env::var(name)
        .ok()
        .and_then(|value| value.parse::<i64>().ok())
        .filter(|value| (1..=168).contains(value))
        .unwrap_or(default)
}
fn after_hours(from: BsonDateTime, hours: i64) -> BsonDateTime {
    BsonDateTime::from_millis(from.timestamp_millis() + hours * 3_600_000)
}
pub(crate) fn capped_deadline(from: BsonDateTime, hours: i64, tour_start: BsonDateTime) -> BsonDateTime {
    BsonDateTime::from_millis(
        after_hours(from, hours)
            .timestamp_millis()
            .min(tour_start.timestamp_millis()),
    )
}
fn ph_offset() -> FixedOffset {
    FixedOffset::east_opt(8 * 3_600).expect("Philippine offset")
}
pub fn philippine_today() -> String {
    Utc::now()
        .with_timezone(&ph_offset())
        .date_naive()
        .format("%Y-%m-%d")
        .to_string()
}
pub(crate) fn start_utc(date: &str, time: &str) -> laravel::Result<BsonDateTime> {
    let parsed_date = NaiveDate::parse_from_str(date, "%Y-%m-%d").map_err(|_| invalid())?;
    let parsed_time = NaiveTime::parse_from_str(time, "%H:%M").map_err(|_| invalid())?;
    if parsed_date.format("%Y-%m-%d").to_string() != date || parsed_time.format("%H:%M").to_string() != time {
        return Err(invalid());
    }
    let local = NaiveDateTime::new(parsed_date, parsed_time);
    let utc: DateTime<Utc> = local
        .and_local_timezone(ph_offset())
        .single()
        .ok_or_else(invalid)?
        .to_utc();
    Ok(BsonDateTime::from_millis(utc.timestamp_millis()))
}

pub fn price_cents(value: &str) -> Option<i64> {
    let mut parts = value.split('.');
    let whole = parts.next()?;
    let fractional = parts.next();
    if parts.next().is_some()
        || whole.is_empty()
        || !whole.bytes().all(|digit| digit.is_ascii_digit())
        || whole.len() > 7
    {
        return None;
    }
    let cents = match fractional {
        None => 0,
        Some(value) if value.len() == 1 && value.bytes().all(|digit| digit.is_ascii_digit()) => {
            value.parse::<i64>().ok()? * 10
        }
        Some(value) if value.len() == 2 && value.bytes().all(|digit| digit.is_ascii_digit()) => {
            value.parse::<i64>().ok()?
        }
        _ => return None,
    };
    whole.parse::<i64>().ok()?.checked_mul(100)?.checked_add(cents)
}

fn itinerary_days(itinerary: &Document) -> u8 {
    itinerary
        .get_array("activities")
        .ok()
        .and_then(|items| {
            items
                .iter()
                .filter_map(|item| item.as_document()?.get_i32("day").ok())
                .max()
        })
        .unwrap_or(1)
        .clamp(1, 14) as u8
}

fn itinerary_start_time(itinerary: &Document) -> Option<String> {
    itinerary
        .get_array("activities")
        .ok()?
        .iter()
        .filter_map(|item| item.as_document())
        .filter(|item| item.get_i32("day").ok() == Some(1))
        .filter_map(|item| item.get_str("time").ok())
        .filter(|time| NaiveTime::parse_from_str(time, "%H:%M").is_ok())
        .min()
        .map(str::to_owned)
}

pub fn itinerary_supports(published_type: &str, requested_type: &str) -> bool {
    matches!(
        (published_type, requested_type),
        ("both", "exclusive" | "joiners") | ("exclusive", "exclusive") | ("joiners", "joiners")
    )
}

fn departure_matches_itinerary(departure: &Document, offer: &Document, itinerary: &Document) -> bool {
    let Ok(date) = departure.get_str("date") else {
        return false;
    };
    let Ok(expected_dates) = local_dates(date, itinerary_days(itinerary)) else {
        return false;
    };
    let Ok(dates) = departure.get_array("dates") else {
        return false;
    };
    departure.get_str("itinerary_slug").ok() == offer.get_str("itinerary_slug").ok()
        && departure.get_i32("itinerary_version").ok() == itinerary.get_i32("version").ok()
        && dates.len() == expected_dates.len()
        && dates
            .iter()
            .filter_map(Bson::as_str)
            .eq(expected_dates.iter().map(String::as_str))
}

pub async fn ensure_indexes(db: &Database) -> laravel::Result<()> {
    let unique = IndexOptions::builder().unique(true).build();
    db.collection::<Document>("tourist_bookings")
        .create_index(
            IndexModel::builder()
                .keys(doc! { "tourist_id": 1, "idempotency_key": 1 })
                .options(unique.clone())
                .build(),
        )
        .await
        .map_err(database_error)?;
    db.collection::<Document>("tour_departures")
        .create_index(
            IndexModel::builder()
                .keys(doc! { "guide_id": 1, "date": 1, "time": 1 })
                .options(unique)
                .build(),
        )
        .await
        .map_err(database_error)?;
    db.collection::<Document>("tourist_bookings")
        .create_index(
            IndexModel::builder()
                .keys(doc! { "status": 1, "expires_at": 1 })
                .build(),
        )
        .await
        .map_err(database_error)?;
    db.collection::<Document>("tourist_bookings")
        .create_index(
            IndexModel::builder()
                .keys(doc! { "tourist_id": 1, "departure_id": 1, "active_reservation": 1 })
                .options(
                    IndexOptions::builder()
                        .unique(true)
                        .partial_filter_expression(doc! { "active_reservation": true })
                        .build(),
                )
                .build(),
        )
        .await
        .map_err(database_error)?;
    Ok(())
}

pub(crate) async fn approved_guide(
    db: &Database,
    guide_id: &str,
    session: &mut ClientSession,
) -> laravel::Result<Document> {
    db.collection::<Document>("guide_profiles")
        .find_one(doc! { "user_id": guide_id, "published": true, "approved": true, "status": "active" })
        .session(session)
        .await
        .map_err(database_error)?
        .ok_or_else(|| laravel::abort(404))
}
pub(crate) async fn published_experience(
    db: &Database,
    slug: &str,
    session: &mut ClientSession,
) -> laravel::Result<Document> {
    let filter = doc! { "slug": slug, "published": true, "archived": { "$ne": true }, "closed": { "$ne": true } };
    let tour = match db
        .collection::<Document>("tours")
        .find_one(filter.clone())
        .session(&mut *session)
        .await
        .map_err(database_error)?
    {
        Some(found) => found,
        None => db
            .collection::<Document>("experiences")
            .find_one(filter)
            .session(&mut *session)
            .await
            .map_err(database_error)?
            .ok_or_else(|| laravel::abort(404))?,
    };
    let destination = tour.get_str("destination_slug").map_err(|_| laravel::abort(404))?;
    db.collection::<Document>("destinations")
        .find_one(
            doc! { "slug": destination, "published": true, "archived": { "$ne": true }, "closed": { "$ne": true } },
        )
        .session(session)
        .await
        .map_err(database_error)?
        .ok_or_else(|| laravel::abort(404))?;
    Ok(tour)
}
pub(crate) async fn published_itinerary(
    db: &Database,
    guide_id: &str,
    experience_slug: &str,
    itinerary_slug: &str,
    session: &mut ClientSession,
) -> laravel::Result<Document> {
    db.collection::<Document>("itineraries").find_one(doc! { "slug": itinerary_slug, "guide_id": guide_id, "experience_slug": experience_slug, "published": true }).session(session).await.map_err(database_error)?.ok_or_else(|| laravel::abort(404))
}

pub(crate) async fn commit(session: &mut ClientSession) -> laravel::Result<()> {
    for _ in 0..3 {
        match session.commit_transaction().await {
            Ok(()) => return Ok(()),
            Err(error) if error.contains_label("UnknownTransactionCommitResult") => continue,
            Err(error) => return Err(database_error(error)),
        }
    }
    Err(laravel::abort(503))
}

pub(crate) async fn release_day_locks(
    db: &Database,
    guide_id: &str,
    tour_id: &str,
    days: &[String],
    session: &mut ClientSession,
) -> laravel::Result<()> {
    for date in days {
        db.collection::<Document>("guide_availability")
            .delete_one(doc! { "_id": format!("{guide_id}:{date}"), "tour_id": tour_id })
            .session(&mut *session)
            .await
            .map_err(database_error)?;
    }
    Ok(())
}

pub(crate) async fn claim_days(
    db: &Database,
    guide_id: &str,
    tour_id: &str,
    kind: &str,
    dates: &[String],
    session: &mut ClientSession,
) -> laravel::Result<()> {
    for date in dates {
        db.collection::<Document>("guide_availability").insert_one(doc! { "_id": format!("{guide_id}:{date}"), "guide_id": guide_id, "date": date, "kind": kind, "tour_id": tour_id, "created_at": now() }).session(&mut *session).await.map_err(database_error)?;
    }
    Ok(())
}

pub struct OfferDraft {
    pub experience_slug: String,
    pub itinerary_slug: String,
    pub exclusive_price: String,
    pub maximum_participants: i32,
    pub reservation_fee: String,
    pub cancellation_policy: String,
    pub cancellation_cutoff_hours: i32,
    pub inclusions: String,
    pub exclusions: String,
}

pub async fn save_offer(guide_id: &str, draft: OfferDraft) -> laravel::Result<Value> {
    let price = price_cents(&draft.exclusive_price).ok_or_else(invalid)?;
    let fee = price_cents(&draft.reservation_fee).ok_or_else(invalid)?;
    if draft.maximum_participants < 1
        || draft.maximum_participants > 100
        || draft.cancellation_policy.trim().len() < 20
        || draft.cancellation_policy.len() > 1000
        || !(0..=168).contains(&draft.cancellation_cutoff_hours)
        || draft.inclusions.len() > 1000
        || draft.exclusions.len() > 1000
    {
        return Err(invalid());
    }
    let db = mongo::database().await?;
    let client = mongo::client().await?;
    let mut session = client.start_session().await.map_err(database_error)?;
    session.start_transaction().await.map_err(database_error)?;
    let result = async {
        let profile = approved_guide(&db, guide_id, &mut session).await?;
        let experience = published_experience(&db, &draft.experience_slug, &mut session).await?;
        let itinerary = published_itinerary(&db, guide_id, &draft.experience_slug, &draft.itinerary_slug, &mut session).await?;
        if itinerary_start_time(&itinerary).is_none() { return Err(invalid()); }
        let itinerary_type = itinerary.get_str("tour_type").map_err(|_| invalid())?;
        if !itinerary_supports(itinerary_type, "exclusive") && !itinerary_supports(itinerary_type, "joiners") { return Err(invalid()); }
        if itinerary_supports(itinerary_type, "exclusive") && fee > price { return Err(invalid()); }
        let id = format!("{guide_id}:{}", draft.experience_slug);
        let old = db.collection::<Document>("tour_offers").find_one(doc! { "_id": &id }).session(&mut session).await.map_err(database_error)?;
        let version = old.as_ref().and_then(|item| item.get_i32("version").ok()).unwrap_or(0) + 1;
        db.collection::<Document>("tour_offers").update_one(doc! { "_id": &id }, doc! { "$set": { "guide_id": guide_id, "guide_slug": profile.get_str("slug").unwrap_or(""), "guide_name": profile.get_str("name").unwrap_or(""), "experience_slug": &draft.experience_slug, "experience_title": experience.get_str("title").unwrap_or(""), "destination_slug": experience.get_str("destination_slug").unwrap_or(""), "itinerary_slug": &draft.itinerary_slug, "itinerary_title": itinerary.get_str("title").unwrap_or(""), "duration_days": i32::from(itinerary_days(&itinerary)), "exclusive_price_cents": price, "maximum_participants": draft.maximum_participants, "reservation_fee_cents": fee, "cancellation_policy": draft.cancellation_policy.trim(), "cancellation_cutoff_hours": draft.cancellation_cutoff_hours, "inclusions": draft.inclusions.trim(), "exclusions": draft.exclusions.trim(), "active": true, "version": version, "updated_at": now() }, "$setOnInsert": { "created_at": now() } }).upsert(true).session(&mut session).await.map_err(database_error)?;
        Ok::<_, laravel::Error>(json!({ "id": id, "version": version }))
    }.await;
    match result {
        Ok(value) => {
            commit(&mut session).await?;
            Ok(value)
        }
        Err(error) => {
            let _ = session.abort_transaction().await;
            Err(error)
        }
    }
}

fn offer_view(offer: &Document) -> Value {
    json!({
        "id": offer.get_str("_id").unwrap_or(""),
        "guide_slug": offer.get_str("guide_slug").unwrap_or(""),
        "guide_name": offer.get_str("guide_name").unwrap_or(""),
        "experience_slug": offer.get_str("experience_slug").unwrap_or(""),
        "experience_title": offer.get_str("experience_title").unwrap_or(""),
        "destination_slug": offer.get_str("destination_slug").unwrap_or(""),
        "itinerary_slug": offer.get_str("itinerary_slug").unwrap_or(""),
        "itinerary_title": offer.get_str("itinerary_title").unwrap_or(""),
        "duration_days": offer.get_i32("duration_days").unwrap_or(1),
        "exclusive_price_cents": offer.get_i64("exclusive_price_cents").unwrap_or(0),
        "maximum_participants": offer.get_i32("maximum_participants").unwrap_or(1),
        "reservation_fee_cents": offer.get_i64("reservation_fee_cents").unwrap_or(0),
        "cancellation_policy": offer.get_str("cancellation_policy").unwrap_or(""),
        "cancellation_cutoff_hours": offer.get_i32("cancellation_cutoff_hours").unwrap_or(0),
        "inclusions": offer.get_str("inclusions").unwrap_or(""),
        "exclusions": offer.get_str("exclusions").unwrap_or(""),
        "version": offer.get_i32("version").unwrap_or(1),
    })
}

fn departure_view(departure: &Document) -> Value {
    let max = departure.get_i32("maximum_participants").unwrap_or(0);
    let held = departure.get_i32("held_seats").unwrap_or(0);
    let confirmed = departure.get_i32("confirmed_seats").unwrap_or(0);
    json!({ "id": departure.get_str("_id").unwrap_or(""),
        "offer_id": departure.get_str("offer_id").unwrap_or(""),
        "experience_slug": departure.get_str("experience_slug").unwrap_or(""),
        "date": departure.get_str("date").unwrap_or(""),
        "time": departure.get_str("time").unwrap_or(""),
        "minimum_participants": departure.get_i32("minimum_participants").unwrap_or(1),
        "maximum_participants": max, "held_seats": held, "confirmed_seats": confirmed,
        "remaining_seats": (max - held - confirmed).max(0),
        "price_per_person_cents": departure.get_i64("price_per_person_cents").unwrap_or(0),
        "cutoff_at": departure.get_datetime("cutoff_at").ok().map(|date| date.to_string()),
        "status": departure.get_str("status").unwrap_or("draft") })
}

pub async fn options(experience_slug: &str, guide_slug: Option<&str>) -> laravel::Result<Value> {
    if experience_slug.len() > 120
        || !experience_slug
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
    {
        return Err(invalid());
    }
    let db = mongo::database().await?;
    let client = mongo::client().await?;
    let mut session = client.start_session().await.map_err(database_error)?;
    session.start_transaction().await.map_err(database_error)?;
    published_experience(&db, experience_slug, &mut session).await?;
    let mut cursor = db
        .collection::<Document>("tour_offers")
        .find(doc! { "experience_slug": experience_slug, "active": true })
        .session(&mut session)
        .await
        .map_err(database_error)?;
    let mut offers = Vec::new();
    let mut departures = Vec::new();
    while cursor.advance(&mut session).await.map_err(database_error)? {
        let offer = cursor.deserialize_current().map_err(database_error)?;
        let guide_id = offer.get_str("guide_id").unwrap_or("");
        if guide_slug.is_some_and(|slug| offer.get_str("guide_slug").unwrap_or("") != slug) {
            continue;
        }
        if approved_guide(&db, guide_id, &mut session).await.is_err() {
            continue;
        }
        let Ok(itinerary) = published_itinerary(
            &db,
            guide_id,
            experience_slug,
            offer.get_str("itinerary_slug").unwrap_or(""),
            &mut session,
        )
        .await
        else {
            continue;
        };
        let itinerary_type = itinerary.get_str("tour_type").unwrap_or("");
        if !itinerary_supports(itinerary_type, "exclusive") && !itinerary_supports(itinerary_type, "joiners") {
            continue;
        }
        let id = offer.get_str("_id").unwrap_or("");
        let mut view = offer_view(&offer);
        view["tour_type"] = json!(itinerary_type);
        view["itinerary"] = json!({ "meeting_point": itinerary.get_str("meeting_point").unwrap_or(""), "instructions": itinerary.get_str("instructions").unwrap_or(""), "activities": itinerary.get_array("activities").ok() });
        view["booking_policy"] =
            crate::services::booking_operations::public_policy_for_offer(&db, guide_id, &offer, &mut session).await?;
        view["transportation_options"] = Value::Array(
            crate::services::booking_operations::public_transport_for_guide(&db, guide_id, &mut session).await?,
        );
        offers.push(view);
        let mut schedules = db
            .collection::<Document>("tour_departures")
            .find(
                doc! { "offer_id": id, "status": { "$in": ["open", "full"] }, "date": { "$gte": philippine_today() }, "cutoff_at": { "$gt": now() } },
            )
            .sort(doc! { "date": 1, "time": 1 })
            .session(&mut session)
            .await
            .map_err(database_error)?;
        while schedules.advance(&mut session).await.map_err(database_error)? {
            let departure = schedules.deserialize_current().map_err(database_error)?;
            if departure_matches_itinerary(&departure, &offer, &itinerary) {
                departures.push(departure_view(&departure));
            }
        }
    }
    let _ = session.abort_transaction().await;
    Ok(json!({ "offers": offers, "departures": departures }))
}

pub struct DepartureDraft {
    pub offer_id: String,
    pub date: String,
    pub time: String,
    pub cutoff_date: String,
    pub cutoff_time: String,
    pub minimum_participants: i32,
    pub maximum_participants: i32,
    pub price_per_person: String,
    pub open: bool,
}

pub async fn create_departure(guide_id: &str, draft: DepartureDraft) -> laravel::Result<Value> {
    let price = price_cents(&draft.price_per_person).ok_or_else(invalid)?;
    let start = start_utc(&draft.date, &draft.time)?;
    let cutoff = start_utc(&draft.cutoff_date, &draft.cutoff_time)?;
    if draft.date < philippine_today()
        || start <= now()
        || cutoff <= now()
        || cutoff >= start
        || draft.minimum_participants < 1
        || draft.maximum_participants < draft.minimum_participants
        || draft.maximum_participants > 100
        || price == 0
    {
        return Err(invalid());
    }
    let db = mongo::database().await?;
    ensure_indexes(&db).await?;
    let client = mongo::client().await?;
    let mut session = client.start_session().await.map_err(database_error)?;
    session.start_transaction().await.map_err(database_error)?;
    let result = async {
        approved_guide(&db, guide_id, &mut session).await?;
        let offer = db.collection::<Document>("tour_offers").find_one(doc! { "_id": &draft.offer_id, "guide_id": guide_id, "active": true }).session(&mut session).await.map_err(database_error)?.ok_or_else(|| laravel::abort(404))?;
        let experience_slug = offer.get_str("experience_slug").map_err(|_| invalid())?;
        published_experience(&db, experience_slug, &mut session).await?;
        let itinerary = published_itinerary(&db, guide_id, experience_slug, offer.get_str("itinerary_slug").unwrap_or(""), &mut session).await?;
        if !itinerary_supports(itinerary.get_str("tour_type").unwrap_or(""), "joiners") { return Err(conflict()); }
        let days = local_dates(&draft.date, itinerary_days(&itinerary)).map_err(|_| invalid())?;
        let id = new_id();
        if draft.open { claim_days(&db, guide_id, &id, "joiners", &days, &mut session).await?; }
        db.collection::<Document>("tour_departures").insert_one(doc! { "_id": &id, "guide_id": guide_id, "offer_id": &draft.offer_id, "experience_slug": experience_slug, "itinerary_slug": offer.get_str("itinerary_slug").unwrap_or(""), "itinerary_version": itinerary.get_i32("version").unwrap_or(1), "date": &draft.date, "time": &draft.time, "dates": &days, "start_at": start, "cutoff_at": cutoff, "minimum_participants": draft.minimum_participants, "maximum_participants": draft.maximum_participants, "price_per_person_cents": price, "held_seats": 0, "confirmed_seats": 0, "status": if draft.open { "open" } else { "draft" }, "created_at": now(), "updated_at": now() }).session(&mut session).await.map_err(database_error)?;
        Ok::<_, laravel::Error>(json!({ "id": id, "status": if draft.open { "open" } else { "draft" } }))
    }.await;
    match result {
        Ok(value) => {
            commit(&mut session).await?;
            Ok(value)
        }
        Err(error) => {
            let _ = session.abort_transaction().await;
            Err(error)
        }
    }
}

pub async fn guide_departures(guide_id: &str) -> laravel::Result<Vec<Value>> {
    let mut cursor = mongo::database()
        .await?
        .collection::<Document>("tour_departures")
        .find(doc! { "guide_id": guide_id })
        .sort(doc! { "date": -1 })
        .limit(100)
        .await
        .map_err(database_error)?;
    let mut items = Vec::new();
    while cursor.advance().await.map_err(database_error)? {
        items.push(departure_view(&cursor.deserialize_current().map_err(database_error)?));
    }
    Ok(items)
}

pub async fn calendar(guide_id: &str, month: &str) -> laravel::Result<Value> {
    let parsed = NaiveDate::parse_from_str(&format!("{month}-01"), "%Y-%m-%d").map_err(|_| invalid())?;
    if month.len() != 7 || parsed.format("%Y-%m").to_string() != month {
        return Err(invalid());
    }
    let db = mongo::database().await?;
    let mut cursor = db
        .collection::<Document>("guide_availability")
        .find(doc! { "guide_id": guide_id, "date": { "$regex": format!("^{month}-") } })
        .await
        .map_err(database_error)?;
    let mut days = Vec::new();
    while cursor.advance().await.map_err(database_error)? {
        let item = cursor.deserialize_current().map_err(database_error)?;
        days.push(json!({ "date": item.get_str("date").unwrap_or(""), "kind": item.get_str("kind").unwrap_or("blocked"), "tour_id": item.get_str("tour_id").ok() }));
    }
    let mut pending = db.collection::<Document>("tourist_bookings").find(doc! { "guide_id": guide_id, "tour_type": "exclusive", "status": "pending", "dates": { "$regex": format!("^{month}-") } }).await.map_err(database_error)?;
    while pending.advance().await.map_err(database_error)? {
        let item = pending.deserialize_current().map_err(database_error)?;
        if let Ok(dates) = item.get_array("dates") {
            for day in dates
                .iter()
                .filter_map(Bson::as_str)
                .filter(|day| day.starts_with(month))
            {
                days.push(json!({ "date": day, "kind": "pending", "tour_id": item.get_str("_id").ok() }));
            }
        }
    }
    Ok(json!({ "days": days }))
}

pub async fn set_block(guide_id: &str, date: &str, blocked: bool) -> laravel::Result<()> {
    if date < philippine_today().as_str() || local_dates(date, 1).is_err() {
        return Err(invalid());
    }
    let db = mongo::database().await?;
    let id = format!("{guide_id}:{date}");
    if blocked {
        db.collection::<Document>("guide_availability")
            .insert_one(doc! { "_id": id, "guide_id": guide_id, "date": date, "kind": "blocked", "created_at": now() })
            .await
            .map_err(database_error)?;
    } else {
        let result = db
            .collection::<Document>("guide_availability")
            .delete_one(doc! { "_id": id, "guide_id": guide_id, "kind": "blocked" })
            .await
            .map_err(database_error)?;
        if result.deleted_count == 0 {
            return Err(conflict());
        }
    }
    Ok(())
}

pub struct DepartureChange {
    pub action: String,
    pub reason: String,
    pub date: Option<String>,
    pub time: Option<String>,
    pub cutoff_date: Option<String>,
    pub cutoff_time: Option<String>,
}

pub async fn change_departure(guide_id: &str, id: &str, change: DepartureChange) -> laravel::Result<Value> {
    if id.len() != 24 || !id.bytes().all(|byte| byte.is_ascii_hexdigit()) || change.reason.len() > 500 {
        return Err(invalid());
    }
    if change.action == "cancel" && change.reason.trim().len() < 5 {
        return Err(invalid());
    }
    let db = mongo::database().await?;
    let client = mongo::client().await?;
    let mut session = client.start_session().await.map_err(database_error)?;
    session.start_transaction().await.map_err(database_error)?;
    let result = async {
        let collection = db.collection::<Document>("tour_departures");
        let departure = collection.find_one(doc! { "_id": id, "guide_id": guide_id }).session(&mut session).await.map_err(database_error)?.ok_or_else(|| laravel::abort(404))?;
        let old = departure.get_str("status").map_err(|_| invalid())?;
        let dates: Vec<String> = departure.get_array("dates").map_err(|_| invalid())?.iter().filter_map(|item| item.as_str().map(str::to_owned)).collect();
        let mut updates = doc! { "updated_at": now() };
        let mut affected = Vec::new();
        match change.action.as_str() {
            "open" if matches!(old, "draft" | "closed" | "rescheduled") => {
                if departure.get_datetime("cutoff_at").map_err(|_| invalid())? <= &now() { return Err(conflict()); }
                let first_lock = db.collection::<Document>("guide_availability").find_one(doc! { "_id": format!("{guide_id}:{}", dates.first().ok_or_else(invalid)?), "tour_id": id }).session(&mut session).await.map_err(database_error)?;
                if first_lock.is_none() { claim_days(&db, guide_id, id, "joiners", &dates, &mut session).await?; }
                let used = departure.get_i32("held_seats").unwrap_or(0) + departure.get_i32("confirmed_seats").unwrap_or(0);
                updates.insert("status", if used >= departure.get_i32("maximum_participants").unwrap_or(0) { "full" } else { "open" });
            }
            "close" if matches!(old, "open" | "full") => { updates.insert("status", "closed"); }
            "complete" if matches!(old, "open" | "full" | "closed") => {
                if departure.get_datetime("start_at").map_err(|_| invalid())? > &now() { return Err(conflict()); }
                updates.insert("status", "completed");
                let mut cursor = db.collection::<Document>("tourist_bookings").find(doc! { "departure_id": id, "status": "confirmed" }).session(&mut session).await.map_err(database_error)?;
                let mut candidates = Vec::new();
                while cursor.advance(&mut session).await.map_err(database_error)? {
                    candidates.push(cursor.deserialize_current().map_err(database_error)?);
                }
                for booking in candidates {
                    let booking_id = booking.get_str("_id").map_err(|_| invalid())?;
                    let has_no_show = db.collection::<Document>("no_show_records").find_one(doc! { "_id": booking_id, "status": "reported_by_guide" }).session(&mut session).await.map_err(database_error)?.is_some();
                    if has_no_show { continue; }
                    let completed_at = now();
                    db.collection::<Document>("tourist_bookings").update_one(doc! { "_id": booking_id, "status": "confirmed" }, doc! { "$set": { "status": "completed", "active_reservation": false, "completed_at": completed_at, "updated_at": completed_at } }).session(&mut session).await.map_err(database_error)?;
                    db.collection::<Document>("tour_completions").update_one(doc! { "_id": booking_id }, doc! { "$setOnInsert": { "booking_id": booking_id, "departure_id": id, "guide_id": guide_id, "tourist_id": booking.get_str("tourist_id").unwrap_or(""), "notes": change.reason.trim(), "completed_at": completed_at } }).upsert(true).session(&mut session).await.map_err(database_error)?;
                    db.collection::<Document>("booking_status_history").insert_one(doc! { "booking_id": booking_id, "actor_id": guide_id, "from": "confirmed", "to": "completed", "reason": change.reason.trim(), "created_at": completed_at }).session(&mut session).await.map_err(database_error)?;
                    affected.push(booking);
                }
            }
            "cancel" if matches!(old, "draft" | "open" | "full" | "closed" | "rescheduled") => {
                let mut cursor = db.collection::<Document>("tourist_bookings").find(doc! { "departure_id": id, "status": { "$in": ["pending", "accepted_awaiting_payment", "confirmed"] } }).session(&mut session).await.map_err(database_error)?;
                while cursor.advance(&mut session).await.map_err(database_error)? { affected.push(cursor.deserialize_current().map_err(database_error)?); }
                for booking in &affected {
                    let booking_id = booking.get_str("_id").map_err(|_| invalid())?;
                    let old_status = booking.get_str("status").map_err(|_| invalid())?;
                    db.collection::<Document>("tourist_bookings").update_one(doc! { "_id": booking_id, "status": old_status }, doc! { "$set": { "status": "cancelled", "active_reservation": false, "closed_reason": change.reason.trim(), "cancellation_category": "guide_cancellation", "closed_at": now(), "expires_at": Bson::Null, "updated_at": now() } }).session(&mut session).await.map_err(database_error)?;
                    db.collection::<Document>("seat_holds").update_one(doc! { "_id": booking_id, "status": "active" }, doc! { "$set": { "status": "released", "updated_at": now() } }).session(&mut session).await.map_err(database_error)?;
                    db.collection::<Document>("booking_status_history").insert_one(doc! { "booking_id": booking_id, "actor_id": guide_id, "from": old_status, "to": "cancelled", "reason": change.reason.trim(), "created_at": now() }).session(&mut session).await.map_err(database_error)?;
                    crate::services::booking_operations::record_cancellation_in_tx(&db, booking, guide_id, "guide", "guide_cancellation", change.reason.trim(), &mut session).await?;
                }
                if old != "draft" { release_day_locks(&db, guide_id, id, &dates, &mut session).await?; }
                updates.insert("status", "cancelled"); updates.insert("held_seats", 0); updates.insert("confirmed_seats", 0);
            }
            "reschedule" if matches!(old, "draft" | "open" | "full" | "closed" | "rescheduled") => {
                let date = change.date.as_deref().ok_or_else(invalid)?;
                let time = change.time.as_deref().ok_or_else(invalid)?;
                let cutoff_date = change.cutoff_date.as_deref().ok_or_else(invalid)?;
                let cutoff_time = change.cutoff_time.as_deref().ok_or_else(invalid)?;
                let start = start_utc(date, time)?;
                let cutoff = start_utc(cutoff_date, cutoff_time)?;
                if start <= now() || cutoff <= now() || cutoff >= start { return Err(invalid()); }
                let next_dates = local_dates(date, dates.len() as u8).map_err(|_| invalid())?;
                let same_days = next_dates == dates;
                if same_days && departure.get_str("time").unwrap_or("") == time && departure.get_datetime("cutoff_at").is_ok_and(|current| *current == cutoff) { return Err(conflict()); }
                if old != "draft" && !same_days {
                    release_day_locks(&db, guide_id, id, &dates, &mut session).await?;
                    claim_days(&db, guide_id, id, "joiners", &next_dates, &mut session).await?;
                }
                let mut cursor = db.collection::<Document>("tourist_bookings").find(doc! { "departure_id": id, "status": { "$in": ["pending", "accepted_awaiting_payment", "confirmed"] } }).session(&mut session).await.map_err(database_error)?;
                while cursor.advance(&mut session).await.map_err(database_error)? { affected.push(cursor.deserialize_current().map_err(database_error)?); }
                for booking in &affected {
                    let booking_id = booking.get_str("_id").map_err(|_| invalid())?;
                    let mut fields = doc! { "date": date, "time": time, "dates": &next_dates, "updated_at": now() };
                    if booking.get_datetime("expires_at").is_ok_and(|deadline| deadline > &start) {
                        fields.insert("expires_at", start);
                        db.collection::<Document>("seat_holds").update_one(doc! { "_id": booking_id, "status": "active" }, doc! { "$set": { "expires_at": start } }).session(&mut session).await.map_err(database_error)?;
                    }
                    db.collection::<Document>("tourist_bookings").update_one(doc! { "_id": booking_id }, doc! { "$set": fields }).session(&mut session).await.map_err(database_error)?;
                }
                db.collection::<Document>("departure_schedule_history").insert_one(doc! { "departure_id": id, "guide_id": guide_id, "old_date": departure.get_str("date").unwrap_or(""), "old_time": departure.get_str("time").unwrap_or(""), "new_date": date, "new_time": time, "reason": change.reason.trim(), "created_at": now() }).session(&mut session).await.map_err(database_error)?;
                updates.insert("status", "rescheduled"); updates.insert("date", date); updates.insert("time", time); updates.insert("dates", mongodb::bson::to_bson(&next_dates).map_err(|_| invalid())?); updates.insert("start_at", start); updates.insert("cutoff_at", cutoff); updates.insert("schedule_version", departure.get_i32("schedule_version").unwrap_or(1) + 1);
            }
            _ => return Err(conflict()),
        }
        let updated = collection.update_one(doc! { "_id": id, "guide_id": guide_id, "status": old }, doc! { "$set": updates.clone() }).session(&mut session).await.map_err(database_error)?;
        if updated.matched_count != 1 { return Err(conflict()); }
        db.collection::<Document>("audit_logs").insert_one(doc! { "actor_id": guide_id, "action": format!("departure_{}", change.action), "resource": id, "reason": change.reason.trim(), "created_at": now() }).session(&mut session).await.map_err(database_error)?;
        let mut result = departure;
        result.extend(updates);
        Ok::<_, laravel::Error>((result, affected))
    }.await;
    match result {
        Ok((departure, affected)) => {
            commit(&mut session).await?;
            if matches!(change.action.as_str(), "cancel" | "reschedule" | "complete") {
                for mut booking in affected {
                    if change.action == "cancel" {
                        booking.insert("status", "cancelled");
                    } else if change.action == "complete" {
                        booking.insert("status", "completed");
                    }
                    let (event, kind, message) = match change.action.as_str() {
                        "cancel" => (
                            "departure-cancelled".to_owned(),
                            notifications::BookingNoticeKind::Cancelled,
                            "The guide cancelled this scheduled departure. Review your booking and contact the guide about any external payment.".to_owned(),
                        ),
                        "complete" => (
                            "completed".to_owned(),
                            notifications::BookingNoticeKind::Completed,
                            "Your scheduled tour has been marked completed by your guide. You can now submit a verified review in My Reviews.".to_owned(),
                        ),
                        _ => (
                            format!(
                                "departure-rescheduled-{}",
                                departure.get_i32("schedule_version").unwrap_or(1)
                            ),
                            notifications::BookingNoticeKind::ItineraryChanged,
                            format!(
                                "The guide moved this departure to {} at {}. Review your booking for the new schedule.",
                                departure.get_str("date").unwrap_or(""),
                                departure.get_str("time").unwrap_or("")
                            ),
                        ),
                    };
                    booking_notice(&booking, &event, kind, &message).await;
                }
            }
            Ok(departure_view(&departure))
        }
        Err(error) => {
            let _ = session.abort_transaction().await;
            Err(error)
        }
    }
}

#[derive(Clone, serde::Serialize)]
pub struct BookingRequest {
    pub offer_id: String,
    pub tour_type: String,
    pub date: Option<String>,
    pub departure_id: Option<String>,
    pub participants: i32,
    pub transportation: String,
    pub pickup_location: String,
    pub special_requests: String,
    pub terms_accepted: bool,
    pub idempotency_key: String,
}

fn fingerprint(request: &BookingRequest) -> laravel::Result<String> {
    let bytes = serde_json::to_vec(request).map_err(|_| invalid())?;
    Ok(Sha256::digest(bytes).iter().map(|byte| format!("{byte:02x}")).collect())
}

pub(crate) fn booking_view(booking: &Document) -> Value {
    let total = booking
        .get_i64("total_price_cents")
        .unwrap_or_else(|_| booking.get_i64("price_cents").unwrap_or(0));
    let paid = booking.get_i64("verified_paid_cents").unwrap_or(0);
    let remaining = (total - paid).max(0);
    json!({
        "id": booking.get_str("_id").unwrap_or(""),
        "tour_type": booking.get_str("tour_type").unwrap_or(""),
        "guide_name": booking.get_str("guide_name").unwrap_or(""),
        "guide_slug": booking.get_str("guide_slug").unwrap_or(""),
        "tourist_name": booking.get_str("tourist_name").unwrap_or(""),
        "experience_slug": booking.get_str("experience_slug").unwrap_or(""),
        "experience_title": booking.get_str("experience_title").unwrap_or(""),
        "destination_slug": booking.get_str("destination_slug").unwrap_or(""),
        "date": booking.get_str("date").unwrap_or(""),
        "time": booking.get_str("time").unwrap_or(""),
        "original_date": booking.get_str("original_date").ok(),
        "original_time": booking.get_str("original_time").ok(),
        "departure_id": booking.get_str("departure_id").ok(),
        "participants": booking.get_i32("participants").unwrap_or(0),
        "transportation": booking.get_str("transportation").unwrap_or(""),
        "pickup_location": booking.get_str("pickup_location").unwrap_or(""),
        "special_requests": booking.get_str("special_requests").unwrap_or(""),
        "price_cents": total,
        "base_price_cents": booking.get_i64("base_price_cents").unwrap_or(total),
        "transportation_fee_cents": booking.get_i64("transportation_fee_cents").unwrap_or(0),
        "additional_charges_cents": booking.get_i64("additional_charges_cents").unwrap_or(0),
        "additional_charges_note": booking.get_str("additional_charges_note").unwrap_or(""),
        "total_price_cents": total,
        "reservation_fee_cents": booking.get_i64("reservation_fee_cents").unwrap_or(0),
        "verified_paid_cents": paid,
        "remaining_balance_cents": remaining,
        "cancellation_policy": booking.get_str("cancellation_policy").unwrap_or(""),
        "cancellation_cutoff_hours": booking.get_i32("cancellation_cutoff_hours").unwrap_or(0),
        "inclusions": booking.get_str("inclusions").unwrap_or(""),
        "exclusions": booking.get_str("exclusions").unwrap_or(""),
        "itinerary": booking.get_document("itinerary_snapshot").ok(),
        "policy_snapshot": booking.get_document("policy_snapshot").ok(),
        "transportation_arrangement": booking.get_document("transportation_arrangement").ok(),
        "participant_info": booking.get_document("participant_info").ok(),
        "status": booking.get_str("status").unwrap_or(""),
        "payment_status": booking.get_str("payment_status").unwrap_or(""),
        "external_payment_status": booking.get_str("external_payment_status").unwrap_or("unpaid"),
        "expires_at": booking.get_datetime("expires_at").ok().map(|date| date.to_string()),
        "closed_reason": booking.get_str("closed_reason").ok(),
        "cancellation_category": booking.get_str("cancellation_category").ok(),
        "created_at": booking.get_datetime("created_at").ok().map(|date| date.to_string()),
    })
}

pub(crate) async fn booking_notice(
    booking: &Document,
    event: &str,
    kind: notifications::BookingNoticeKind,
    message: &str,
) {
    let (Ok(id), Ok(tourist_id), Ok(tourist_email), Ok(guide_id), Ok(guide_email)) = (
        booking.get_str("_id"),
        booking.get_str("tourist_id"),
        booking.get_str("tourist_email"),
        booking.get_str("guide_id"),
        booking.get_str("guide_email"),
    ) else {
        return;
    };
    notifications::queue_booking_update(
        id,
        event,
        kind,
        message,
        notifications::BookingRecipient {
            user_id: tourist_id,
            email: tourist_email,
            role: "tourist",
        },
        notifications::BookingRecipient {
            user_id: guide_id,
            email: guide_email,
            role: "guide",
        },
    )
    .await;
}

pub async fn create_booking(
    tourist_id: &str,
    tourist_email: &str,
    tourist_name: &str,
    request: BookingRequest,
) -> laravel::Result<Value> {
    if !matches!(request.tour_type.as_str(), "exclusive" | "joiners")
        || request.participants < 1
        || request.participants > 100
        || !matches!(request.transportation.as_str(), "4x4" | "van" | "habal_habal" | "own")
        || request.pickup_location.trim().len() > 200
        || request.special_requests.chars().count() > 500
        || request.special_requests.chars().any(|ch| ch.is_control() && ch != '\n')
        || !request.terms_accepted
        || request.idempotency_key.len() < 16
        || request.idempotency_key.len() > 100
        || !request
            .idempotency_key
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
    {
        return Err(invalid());
    }
    let request_hash = fingerprint(&request)?;
    let db = mongo::database().await?;
    ensure_indexes(&db).await?;
    let bookings = db.collection::<Document>("tourist_bookings");
    if let Some(existing) = bookings
        .find_one(doc! { "tourist_id": tourist_id, "idempotency_key": &request.idempotency_key })
        .await
        .map_err(database_error)?
    {
        return if existing.get_str("request_fingerprint").ok() == Some(request_hash.as_str()) {
            Ok(booking_view(&existing))
        } else {
            Err(conflict())
        };
    }
    let client = mongo::client().await?;
    let mut session = client.start_session().await.map_err(database_error)?;
    session.start_transaction().await.map_err(database_error)?;
    let result = async {
        let offer = db.collection::<Document>("tour_offers").find_one(doc! { "_id": &request.offer_id, "active": true }).session(&mut session).await.map_err(database_error)?.ok_or_else(|| laravel::abort(404))?;
        let guide_id = offer.get_str("guide_id").map_err(|_| invalid())?;
        approved_guide(&db, guide_id, &mut session).await?;
        let experience_slug = offer.get_str("experience_slug").map_err(|_| invalid())?;
        published_experience(&db, experience_slug, &mut session).await?;
        let itinerary = published_itinerary(&db, guide_id, experience_slug, offer.get_str("itinerary_slug").unwrap_or(""), &mut session).await?;
        if !itinerary_supports(itinerary.get_str("tour_type").unwrap_or(""), &request.tour_type) { return Err(conflict()); }
        let guide = db.collection::<Document>("users").find_one(doc! { "id": guide_id, "role": "guide", "status": "active", "email_verified_at": { "$ne": Bson::Null } }).session(&mut session).await.map_err(database_error)?.ok_or_else(|| laravel::abort(404))?;
        let guide_email = guide.get_str("email").map_err(|_| invalid())?;
        let (date, time, departure_id, price) = if request.tour_type == "joiners" {
            if request.date.is_some() { return Err(invalid()); }
            let id = request.departure_id.as_deref().ok_or_else(invalid)?;
            let departure = db.collection::<Document>("tour_departures").find_one(doc! { "_id": id, "offer_id": &request.offer_id, "guide_id": guide_id, "status": "open" }).session(&mut session).await.map_err(database_error)?.ok_or_else(|| laravel::abort(404))?;
            if !departure_matches_itinerary(&departure, &offer, &itinerary) { return Err(conflict()); }
            if departure.get_datetime("cutoff_at").map_err(|_| invalid())? <= &now() { return Err(conflict()); }
            let max = departure.get_i32("maximum_participants").map_err(|_| invalid())?;
            let held = departure.get_i32("held_seats").unwrap_or(0);
            let confirmed = departure.get_i32("confirmed_seats").unwrap_or(0);
            if !capacity_available(max, held, confirmed, request.participants) { return Err(conflict()); }
            let update = db.collection::<Document>("tour_departures").update_one(doc! { "_id": id, "status": "open", "$expr": { "$lte": [{ "$add": ["$held_seats", "$confirmed_seats", request.participants] }, "$maximum_participants"] } }, doc! { "$inc": { "held_seats": request.participants }, "$set": { "status": if held + confirmed + request.participants == max { "full" } else { "open" }, "updated_at": now() } }).session(&mut session).await.map_err(database_error)?;
            if update.matched_count != 1 { return Err(conflict()); }
            (departure.get_str("date").map_err(|_| invalid())?.to_owned(), departure.get_str("time").unwrap_or("").to_owned(), Some(id.to_owned()), departure.get_i64("price_per_person_cents").map_err(|_| invalid())?.checked_mul(i64::from(request.participants)).ok_or_else(invalid)?)
        } else {
            if request.departure_id.is_some() { return Err(invalid()); }
            let date = request.date.as_deref().ok_or_else(invalid)?;
            if date <= philippine_today().as_str() || request.participants > offer.get_i32("maximum_participants").unwrap_or(0) { return Err(invalid()); }
            for day in local_dates(date, itinerary_days(&itinerary)).map_err(|_| invalid())? {
                if db.collection::<Document>("guide_availability").find_one(doc! { "_id": format!("{guide_id}:{day}") }).session(&mut session).await.map_err(database_error)?.is_some() { return Err(conflict()); }
            }
            (date.to_owned(), itinerary_start_time(&itinerary).ok_or_else(invalid)?, None, offer.get_i64("exclusive_price_cents").map_err(|_| invalid())?)
        };
        let (policy_snapshot, transport_doc, transport_fee, reservation_fee, cutoff_hours, policy_text) =
            crate::services::booking_operations::prepare_booking_snapshots(
                &db,
                guide_id,
                &offer,
                &itinerary,
                &request.tour_type,
                &request.transportation,
                request.participants,
                request.pickup_location.trim(),
                &mut session,
            )
            .await?;
        let total_price = price.checked_add(transport_fee).ok_or_else(invalid)?;
        if reservation_fee > total_price { return Err(invalid()); }
        let id = new_id();
        let created = now();
        let expiry = capped_deadline(created, hours("BOOKING_PENDING_HOURS", DEFAULT_PENDING_HOURS), start_utc(&date, &time)?);
        let itinerary_snapshot = doc! { "slug": itinerary.get_str("slug").unwrap_or(""), "title": itinerary.get_str("title").unwrap_or(""), "version": itinerary.get_i32("version").unwrap_or(1), "meeting_point": itinerary.get_str("meeting_point").unwrap_or(""), "instructions": itinerary.get_str("instructions").unwrap_or(""), "activities": itinerary.get("activities").cloned().unwrap_or(Bson::Array(vec![])) };
        let unit_price = if request.tour_type == "joiners" { price / i64::from(request.participants) } else { price };
        let quotation_doc = doc! { "_id": &id, "booking_id": &id, "guide_id": guide_id, "tourist_id": tourist_id, "tour_type": &request.tour_type, "participants": request.participants, "unit_price_cents": unit_price, "base_price_cents": price, "transportation_fee_cents": transport_fee, "additional_charges_cents": 0_i64, "additional_charges_note": "", "total_price_cents": total_price, "reservation_fee_cents": reservation_fee, "verified_paid_cents": 0_i64, "remaining_balance_cents": total_price, "created_at": created, "updated_at": created };
        let mut booking = doc! { "_id": &id, "tourist_id": tourist_id, "tourist_email": tourist_email, "tourist_name": tourist_name, "guide_id": guide_id, "guide_email": guide_email, "guide_name": offer.get_str("guide_name").unwrap_or(""), "guide_slug": offer.get_str("guide_slug").unwrap_or(""), "offer_id": &request.offer_id, "offer_version": offer.get_i32("version").unwrap_or(1), "experience_slug": experience_slug, "experience_title": offer.get_str("experience_title").unwrap_or(""), "destination_slug": offer.get_str("destination_slug").unwrap_or(""), "tour_type": &request.tour_type, "departure_id": departure_id.clone().map(Bson::String).unwrap_or(Bson::Null), "date": &date, "time": &time, "original_date": &date, "original_time": &time, "dates": local_dates(&date, itinerary_days(&itinerary)).map_err(|_| invalid())?, "participants": request.participants, "transportation": &request.transportation, "pickup_location": request.pickup_location.trim(), "special_requests": &request.special_requests };
        booking.extend(doc! { "price_cents": total_price, "base_price_cents": price, "transportation_fee_cents": transport_fee, "additional_charges_cents": 0_i64, "additional_charges_note": "", "total_price_cents": total_price, "reservation_fee_cents": reservation_fee, "verified_paid_cents": 0_i64, "remaining_balance_cents": total_price, "cancellation_policy": &policy_text, "cancellation_cutoff_hours": cutoff_hours, "inclusions": offer.get_str("inclusions").unwrap_or(""), "exclusions": offer.get_str("exclusions").unwrap_or(""), "itinerary_snapshot": itinerary_snapshot, "policy_snapshot": policy_snapshot, "transportation_arrangement": transport_doc.clone(), "participant_info": doc! { "primary_name": tourist_name, "primary_email": tourist_email, "transferred": false }, "status": "pending", "payment_status": "not_started", "external_payment_status": "unpaid", "active_reservation": request.tour_type == "joiners", "expires_at": expiry, "idempotency_key": &request.idempotency_key, "request_fingerprint": &request_hash, "created_at": created, "updated_at": created });
        bookings.insert_one(booking.clone()).session(&mut session).await.map_err(database_error)?;
        db.collection::<Document>("tour_quotations").insert_one(quotation_doc).session(&mut session).await.map_err(database_error)?;
        let mut persisted_transport = transport_doc;
        persisted_transport.insert("_id", &id);
        persisted_transport.insert("booking_id", &id);
        persisted_transport.insert("guide_id", guide_id);
        persisted_transport.insert("tourist_id", tourist_id);
        db.collection::<Document>("transportation_arrangements").insert_one(persisted_transport).session(&mut session).await.map_err(database_error)?;
        if let Some(departure_id) = departure_id { db.collection::<Document>("seat_holds").insert_one(doc! { "_id": &id, "departure_id": departure_id, "guide_id": guide_id, "tourist_id": tourist_id, "seats": request.participants, "expires_at": expiry, "status": "active", "created_at": created }).session(&mut session).await.map_err(database_error)?; }
        db.collection::<Document>("booking_status_history").insert_one(doc! { "booking_id": &id, "actor_id": tourist_id, "from": Bson::Null, "to": "pending", "created_at": created }).session(&mut session).await.map_err(database_error)?;
        db.collection::<Document>("audit_logs").insert_one(doc! { "actor_id": tourist_id, "action": "booking_requested", "resource": &id, "created_at": created }).session(&mut session).await.map_err(database_error)?;
        Ok::<_, laravel::Error>(booking)
    }.await;
    match result {
        Ok(booking) => {
            commit(&mut session).await?;
            booking_notice(
                &booking,
                "requested",
                notifications::BookingNoticeKind::Requested,
                "A tour booking request was submitted.",
            )
            .await;
            Ok(booking_view(&booking))
        }
        Err(error) => {
            let _ = session.abort_transaction().await;
            if let Some(existing) = bookings
                .find_one(doc! { "tourist_id": tourist_id, "idempotency_key": &request.idempotency_key })
                .await
                .map_err(database_error)?
            {
                if existing.get_str("request_fingerprint").ok() == Some(request_hash.as_str()) {
                    return Ok(booking_view(&existing));
                }
            }
            Err(error)
        }
    }
}

pub async fn list_bookings(user_id: &str, role: &str) -> laravel::Result<Vec<Value>> {
    let field = match role {
        "tourist" => "tourist_id",
        "guide" => "guide_id",
        _ => return Err(laravel::abort(403)),
    };
    let mut filter = doc! {};
    filter.insert(field, user_id);
    let mut cursor = mongo::database()
        .await?
        .collection::<Document>("tourist_bookings")
        .find(filter)
        .sort(doc! { "created_at": -1 })
        .limit(100)
        .await
        .map_err(database_error)?;
    let mut items = Vec::new();
    let db = mongo::database().await?;
    while cursor.advance().await.map_err(database_error)? {
        let doc = cursor.deserialize_current().map_err(database_error)?;
        items.push(crate::services::booking_operations::enrich_booking_view(&db, &doc, role).await?);
    }
    Ok(items)
}

pub(crate) fn parse_status(value: &str) -> Option<BookingStatus> {
    match value {
        "pending" => Some(BookingStatus::Pending),
        "accepted_awaiting_payment" => Some(BookingStatus::AcceptedAwaitingPayment),
        "confirmed" => Some(BookingStatus::Confirmed),
        "completed" => Some(BookingStatus::Completed),
        "declined" => Some(BookingStatus::Declined),
        "cancelled" => Some(BookingStatus::Cancelled),
        "expired" => Some(BookingStatus::Expired),
        _ => None,
    }
}

pub(crate) fn status_name(value: BookingStatus) -> &'static str {
    match value {
        BookingStatus::Pending => "pending",
        BookingStatus::AcceptedAwaitingPayment => "accepted_awaiting_payment",
        BookingStatus::Confirmed => "confirmed",
        BookingStatus::Completed => "completed",
        BookingStatus::Declined => "declined",
        BookingStatus::Cancelled => "cancelled",
        BookingStatus::Expired => "expired",
    }
}

pub(crate) fn booking_dates(booking: &Document) -> laravel::Result<Vec<String>> {
    booking
        .get_array("dates")
        .map_err(|_| invalid())?
        .iter()
        .map(|value| value.as_str().map(str::to_owned).ok_or_else(invalid))
        .collect()
}

pub(crate) async fn adjust_departure(
    db: &Database,
    booking: &Document,
    old: BookingStatus,
    new: BookingStatus,
    session: &mut ClientSession,
) -> laravel::Result<()> {
    let Ok(departure_id) = booking.get_str("departure_id") else {
        return Ok(());
    };
    let count = booking.get_i32("participants").map_err(|_| invalid())?;
    let departure = db
        .collection::<Document>("tour_departures")
        .find_one(doc! { "_id": departure_id })
        .session(&mut *session)
        .await
        .map_err(database_error)?
        .ok_or_else(|| laravel::abort(404))?;
    let held = departure.get_i32("held_seats").unwrap_or(0);
    let confirmed = departure.get_i32("confirmed_seats").unwrap_or(0);
    let max = departure.get_i32("maximum_participants").unwrap_or(0);
    let mut next_held = held;
    let mut next_confirmed = confirmed;
    if new == BookingStatus::Confirmed && old != BookingStatus::Confirmed {
        next_held -= count;
        next_confirmed += count;
    } else if matches!(
        new,
        BookingStatus::Cancelled | BookingStatus::Declined | BookingStatus::Expired
    ) {
        if old == BookingStatus::Confirmed {
            next_confirmed -= count;
        } else {
            next_held -= count;
        }
    } else {
        return Ok(());
    }
    if next_held < 0 || next_confirmed < 0 || next_held + next_confirmed > max {
        return Err(conflict());
    }
    let current = departure.get_str("status").unwrap_or("open");
    let status = if matches!(current, "open" | "full") {
        if next_held + next_confirmed == max {
            "full"
        } else {
            "open"
        }
    } else {
        current
    };
    let result = db.collection::<Document>("tour_departures").update_one(doc! { "_id": departure_id, "held_seats": held, "confirmed_seats": confirmed }, doc! { "$set": { "held_seats": next_held, "confirmed_seats": next_confirmed, "status": status, "updated_at": now() } }).session(&mut *session).await.map_err(database_error)?;
    if result.matched_count != 1 {
        return Err(conflict());
    }
    let hold_status = if new == BookingStatus::Confirmed {
        "converted"
    } else {
        "released"
    };
    db.collection::<Document>("seat_holds")
        .update_one(
            doc! { "_id": booking.get_str("_id").unwrap_or(""), "status": "active" },
            doc! { "$set": { "status": hold_status, "updated_at": now() } },
        )
        .session(session)
        .await
        .map_err(database_error)?;
    Ok(())
}

pub async fn change_booking(
    id: &str,
    actor_id: &str,
    role: &str,
    action: BookingAction,
    reason: &str,
) -> laravel::Result<Value> {
    if id.len() != 24 || !id.bytes().all(|byte| byte.is_ascii_hexdigit()) || reason.len() > 500 {
        return Err(invalid());
    }
    if role == "tourist" && !matches!(action, BookingAction::Cancel)
        || role == "guide" && matches!(action, BookingAction::Expire)
        || role == "system" && !matches!(action, BookingAction::Expire)
        || !matches!(role, "tourist" | "guide" | "system")
    {
        return Err(laravel::abort(403));
    }
    if role == "guide" && matches!(action, BookingAction::Cancel | BookingAction::Decline) && reason.trim().len() < 5 {
        return Err(invalid());
    }
    let db = mongo::database().await?;
    let client = mongo::client().await?;
    let mut session = client.start_session().await.map_err(database_error)?;
    session.start_transaction().await.map_err(database_error)?;
    let result = async {
        let booking = db.collection::<Document>("tourist_bookings").find_one(doc! { "_id": id }).session(&mut session).await.map_err(database_error)?.ok_or_else(|| laravel::abort(404))?;
        if role == "tourist" && booking.get_str("tourist_id").ok() != Some(actor_id)
            || role == "guide" && booking.get_str("guide_id").ok() != Some(actor_id) { return Err(laravel::abort(404)); }
        let current = parse_status(booking.get_str("status").map_err(|_| invalid())?).ok_or_else(invalid)?;
        let payment_required = booking.get_i64("reservation_fee_cents").unwrap_or(0) > 0;
        let action = match action { BookingAction::Accept { .. } => BookingAction::Accept { payment_required }, other => other };
        let next = transition(current, action).ok_or_else(conflict)?;
        if matches!(action, BookingAction::Accept { .. } | BookingAction::VerifyPayment) {
            approved_guide(&db, booking.get_str("guide_id").map_err(|_| invalid())?, &mut session).await?;
            if booking.get_datetime("expires_at").is_ok_and(|deadline| deadline <= &now()) { return Err(conflict()); }
            if let Ok(departure_id) = booking.get_str("departure_id") {
                let departure = db.collection::<Document>("tour_departures").find_one(doc! { "_id": departure_id, "guide_id": booking.get_str("guide_id").unwrap_or("") }).session(&mut session).await.map_err(database_error)?.ok_or_else(|| laravel::abort(404))?;
                if matches!(departure.get_str("status").unwrap_or(""), "cancelled" | "completed") || departure.get_datetime("start_at").map_err(|_| invalid())? <= &now() { return Err(conflict()); }
            } else if booking.get_str("date").map_err(|_| invalid())? <= philippine_today().as_str() { return Err(conflict()); }
            let offer_id = booking.get_str("offer_id").map_err(|_| invalid())?;
            let offer = db.collection::<Document>("tour_offers").find_one(doc! { "_id": offer_id, "active": true }).session(&mut session).await.map_err(database_error)?.ok_or_else(|| laravel::abort(404))?;
            published_experience(&db, booking.get_str("experience_slug").map_err(|_| invalid())?, &mut session).await?;
            let snapshot_slug = booking.get_document("itinerary_snapshot").map_err(|_| invalid())?.get_str("slug").map_err(|_| invalid())?;
            let itinerary = published_itinerary(&db, booking.get_str("guide_id").unwrap_or(""), booking.get_str("experience_slug").unwrap_or(""), snapshot_slug, &mut session).await?;
            if offer.get_str("guide_id").ok() != booking.get_str("guide_id").ok() { return Err(conflict()); }
            if !itinerary_supports(itinerary.get_str("tour_type").unwrap_or(""), booking.get_str("tour_type").unwrap_or("")) { return Err(conflict()); }
        }
        if role == "tourist" && current == BookingStatus::Confirmed {
            let date = booking.get_str("date").map_err(|_| invalid())?;
            let time = booking.get_str("time").ok().filter(|time| !time.is_empty()).unwrap_or("00:00");
            let start = start_utc(date, time)?;
            let cutoff = i64::from(booking.get_i32("cancellation_cutoff_hours").unwrap_or(0));
            if now().timestamp_millis() >= start.timestamp_millis() - cutoff * 3_600_000 { return Err(conflict()); }
        }
        if matches!(action, BookingAction::Complete) {
            let date = booking.get_str("date").map_err(|_| invalid())?;
            let time = booking.get_str("time").ok().filter(|t| !t.is_empty()).unwrap_or("00:00");
            if start_utc(date, time)? > now() { return Err(conflict()); }
            if db.collection::<Document>("no_show_records").find_one(doc! { "_id": id, "status": "reported_by_guide" }).session(&mut session).await.map_err(database_error)?.is_some() {
                return Err(conflict());
            }
        }
        if matches!(action, BookingAction::Expire) && booking.get_datetime("expires_at").is_ok_and(|deadline| deadline > &now()) { return Err(conflict()); }
        if booking.get_str("tour_type").ok() == Some("exclusive") {
            let guide_id = booking.get_str("guide_id").map_err(|_| invalid())?;
            let dates = booking_dates(&booking)?;
            if current == BookingStatus::Pending && matches!(action, BookingAction::Accept { .. }) {
                claim_days(&db, guide_id, id, "exclusive", &dates, &mut session).await?;
            } else if matches!(next, BookingStatus::Cancelled | BookingStatus::Expired | BookingStatus::Declined) && current != BookingStatus::Pending {
                release_day_locks(&db, guide_id, id, &dates, &mut session).await?;
            }
        } else { adjust_departure(&db, &booking, current, next, &mut session).await?; }
        let mut updates = doc! { "status": status_name(next), "updated_at": now() };
        if next == BookingStatus::AcceptedAwaitingPayment {
            let policy_hours = booking
                .get_document("policy_snapshot")
                .ok()
                .and_then(|doc| doc.get_i32("payment_deadline_hours").ok())
                .map(i64::from)
                .filter(|value| (1..=168).contains(value))
                .unwrap_or_else(|| hours("BOOKING_PAYMENT_HOURS", DEFAULT_PAYMENT_HOURS));
            let deadline = capped_deadline(now(), policy_hours, start_utc(booking.get_str("date").map_err(|_| invalid())?, booking.get_str("time").map_err(|_| invalid())?)?);
            updates.insert("payment_status", "awaiting_verification");
            updates.insert("external_payment_status", "unpaid");
            updates.insert("expires_at", deadline);
            if booking.get_str("departure_id").is_ok() {
                db.collection::<Document>("seat_holds").update_one(doc! { "_id": id, "status": "active" }, doc! { "$set": { "expires_at": deadline } }).session(&mut session).await.map_err(database_error)?;
            }
        }
        if next == BookingStatus::Confirmed {
            updates.insert("expires_at", Bson::Null);
            if matches!(action, BookingAction::VerifyPayment) {
                let total = booking.get_i64("total_price_cents").unwrap_or_else(|_| booking.get_i64("price_cents").unwrap_or(0));
                let fee = booking.get_i64("reservation_fee_cents").unwrap_or(0);
                let paid = booking.get_i64("verified_paid_cents").unwrap_or(0).max(fee);
                let ext = if paid >= total && total > 0 { "fully_paid" } else { "reservation_paid" };
                updates.insert("payment_status", "verified");
                updates.insert("external_payment_status", ext);
                updates.insert("verified_paid_cents", paid);
                updates.insert("remaining_balance_cents", (total - paid).max(0));
            } else {
                let total = booking.get_i64("total_price_cents").unwrap_or_else(|_| booking.get_i64("price_cents").unwrap_or(0));
                updates.insert("payment_status", "not_required");
                updates.insert("external_payment_status", if total == 0 { "fully_paid" } else { "unpaid" });
            }
        }
        if next == BookingStatus::Completed {
            let completed_at = now();
            updates.insert("completed_at", completed_at);
            updates.insert("active_reservation", false);
            updates.insert("expires_at", Bson::Null);
            db.collection::<Document>("tour_completions")
                .insert_one(doc! {
                    "_id": id,
                    "booking_id": id,
                    "departure_id": booking.get("departure_id").cloned().unwrap_or(Bson::Null),
                    "guide_id": booking.get_str("guide_id").unwrap_or(""),
                    "tourist_id": booking.get_str("tourist_id").unwrap_or(""),
                    "notes": reason.trim(),
                    "completed_at": completed_at,
                })
                .session(&mut session)
                .await
                .map_err(database_error)?;
        }
        if matches!(next, BookingStatus::Cancelled | BookingStatus::Declined | BookingStatus::Expired) {
            updates.insert("closed_reason", reason.trim());
            updates.insert("closed_at", now());
            updates.insert("expires_at", Bson::Null);
            updates.insert("active_reservation", false);
            if next == BookingStatus::Cancelled {
                let category = if role == "guide" { "guide_cancellation" } else { "tourist_request" };
                updates.insert("cancellation_category", category);
                crate::services::booking_operations::record_cancellation_in_tx(
                    &db,
                    &booking,
                    actor_id,
                    role,
                    category,
                    reason.trim(),
                    &mut session,
                )
                .await?;
            }
        }
        let updated = db.collection::<Document>("tourist_bookings").update_one(doc! { "_id": id, "status": status_name(current) }, doc! { "$set": updates.clone() }).session(&mut session).await.map_err(database_error)?;
        if updated.matched_count != 1 { return Err(conflict()); }
        db.collection::<Document>("booking_status_history").insert_one(doc! { "booking_id": id, "actor_id": actor_id, "from": status_name(current), "to": status_name(next), "reason": reason.trim(), "created_at": now() }).session(&mut session).await.map_err(database_error)?;
        db.collection::<Document>("audit_logs").insert_one(doc! { "actor_id": actor_id, "action": format!("booking_{}", status_name(next)), "resource": id, "created_at": now() }).session(&mut session).await.map_err(database_error)?;
        let mut changed = booking;
        changed.extend(updates);
        Ok::<_, laravel::Error>((changed, next))
    }.await;
    match result {
        Ok((booking, next)) => {
            commit(&mut session).await?;
            let kind = match next {
                BookingStatus::AcceptedAwaitingPayment => notifications::BookingNoticeKind::Accepted,
                BookingStatus::Confirmed => notifications::BookingNoticeKind::Confirmed,
                BookingStatus::Completed => notifications::BookingNoticeKind::Completed,
                BookingStatus::Declined => notifications::BookingNoticeKind::Declined,
                BookingStatus::Cancelled => notifications::BookingNoticeKind::Cancelled,
                BookingStatus::Expired => notifications::BookingNoticeKind::Expired,
                BookingStatus::Pending => notifications::BookingNoticeKind::Requested,
            };
            let msg = if next == BookingStatus::Completed {
                "Your tour has been marked completed by your guide. You can now submit a verified review in My Reviews."
                    .to_owned()
            } else {
                format!("Your tour booking is now {}.", status_name(next).replace('_', " "))
            };
            booking_notice(&booking, status_name(next), kind, &msg).await;
            if next == BookingStatus::AcceptedAwaitingPayment {
                booking_notice(
                    &booking,
                    "payment-instructions",
                    notifications::BookingNoticeKind::PaymentInstructionsUpdated,
                    "Payment instructions are now available in My Bookings. Arrange your reservation fee directly with your guide.",
                )
                .await;
            }
            Ok(booking_view(&booking))
        }
        Err(error) => {
            let _ = session.abort_transaction().await;
            Err(error)
        }
    }
}

pub async fn expire_due(limit: usize) -> laravel::Result<usize> {
    let mut cursor = mongo::database()
        .await?
        .collection::<Document>("tourist_bookings")
        .find(doc! { "status": { "$in": ["pending", "accepted_awaiting_payment"] }, "expires_at": { "$lte": now() } })
        .sort(doc! { "expires_at": 1 })
        .limit(limit.min(100) as i64)
        .await
        .map_err(database_error)?;
    let mut expired = 0;
    while cursor.advance().await.map_err(database_error)? {
        let item = cursor.deserialize_current().map_err(database_error)?;
        if let Ok(id) = item.get_str("_id") {
            if change_booking(id, "system", "system", BookingAction::Expire, "Booking deadline passed")
                .await
                .is_ok()
            {
                expired += 1;
            }
        }
    }
    let _ = crate::services::booking_operations::send_due_payment_reminders(limit).await;
    Ok(expired)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BookingStatus {
    Pending,
    AcceptedAwaitingPayment,
    Confirmed,
    Completed,
    Declined,
    Cancelled,
    Expired,
}

#[derive(Clone, Copy, Debug)]
pub enum BookingAction {
    Accept { payment_required: bool },
    VerifyPayment,
    Complete,
    Decline,
    Cancel,
    Expire,
}

pub fn transition(status: BookingStatus, action: BookingAction) -> Option<BookingStatus> {
    match (status, action) {
        (BookingStatus::Pending, BookingAction::Accept { payment_required: true }) => {
            Some(BookingStatus::AcceptedAwaitingPayment)
        }
        (
            BookingStatus::Pending,
            BookingAction::Accept {
                payment_required: false,
            },
        )
        | (BookingStatus::AcceptedAwaitingPayment, BookingAction::VerifyPayment) => Some(BookingStatus::Confirmed),
        (BookingStatus::Confirmed, BookingAction::Complete) => Some(BookingStatus::Completed),
        (BookingStatus::Pending | BookingStatus::AcceptedAwaitingPayment, BookingAction::Decline) => {
            Some(BookingStatus::Declined)
        }
        (
            BookingStatus::Pending | BookingStatus::AcceptedAwaitingPayment | BookingStatus::Confirmed,
            BookingAction::Cancel,
        ) => Some(BookingStatus::Cancelled),
        (BookingStatus::Pending | BookingStatus::AcceptedAwaitingPayment, BookingAction::Expire) => {
            Some(BookingStatus::Expired)
        }
        _ => None,
    }
}

pub fn capacity_available(maximum: i32, held: i32, confirmed: i32, requested: i32) -> bool {
    maximum > 0
        && held >= 0
        && confirmed >= 0
        && requested > 0
        && held
            .checked_add(confirmed)
            .and_then(|used| used.checked_add(requested))
            .is_some_and(|total| total <= maximum)
}

pub fn local_dates(start: &str, days: u8) -> Result<Vec<String>, &'static str> {
    if days == 0 || days > 14 {
        return Err("Tour duration must be 1 to 14 days.");
    }
    let date = NaiveDate::parse_from_str(start, "%Y-%m-%d").map_err(|_| "Choose a valid tour date.")?;
    if date.format("%Y-%m-%d").to_string() != start {
        return Err("Choose a valid tour date.");
    }
    (0..days)
        .map(|day| {
            date.checked_add_signed(Duration::days(i64::from(day)))
                .map(|date| date.format("%Y-%m-%d").to_string())
                .ok_or("Tour date is out of range.")
        })
        .collect()
}
