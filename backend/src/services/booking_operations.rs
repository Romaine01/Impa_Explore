use chrono::NaiveTime;
use mongodb::bson::{Bson, Document, doc};
use mongodb::options::IndexOptions;
use mongodb::{ClientSession, Database, IndexModel};
use serde_json::{Value, json};

use crate::services::bookings::{
    BookingStatus, adjust_departure, approved_guide, booking_dates, booking_notice, booking_view, capped_deadline,
    claim_days, commit, conflict, database_error, hours, invalid, local_dates, new_id, now, parse_status,
    philippine_today, price_cents, published_experience, published_itinerary, release_day_locks, start_utc,
    status_name,
};
use crate::services::{form_rules, mongo, notifications};

pub const TRANSPORT_MODES: [&str; 4] = ["4x4", "van", "habal_habal", "own"];
pub const CANCELLATION_CATEGORIES: [&str; 6] = [
    "tourist_request",
    "guide_cancellation",
    "weather",
    "insufficient_participants",
    "destination_closure",
    "other",
];

fn clean_text(value: &str, min: usize, max: usize) -> laravel::Result<String> {
    let trimmed = value.trim();
    let count = trimmed.chars().count();
    if count < min
        || count > max
        || trimmed
            .chars()
            .any(|ch| ch.is_control() && !matches!(ch, '\n' | '\r' | '\t'))
    {
        return Err(invalid());
    }
    Ok(trimmed.to_owned())
}

fn valid_object_id(id: &str) -> bool {
    id.len() == 24 && id.bytes().all(|byte| byte.is_ascii_hexdigit())
}

pub async fn ensure_phase4_indexes(db: &Database) -> laravel::Result<()> {
    for (collection, keys, unique) in [
        ("booking_policy_versions", doc! { "guide_id": 1, "version": -1 }, true),
        ("transportation_options", doc! { "guide_id": 1, "mode": 1 }, true),
        ("external_payments", doc! { "booking_id": 1, "created_at": -1 }, false),
        (
            "payment_status_history",
            doc! { "booking_id": 1, "created_at": -1 },
            false,
        ),
        (
            "cancellation_records",
            doc! { "booking_id": 1, "created_at": -1 },
            false,
        ),
        (
            "rescheduling_proposals",
            doc! { "booking_id": 1, "created_at": -1 },
            false,
        ),
        (
            "participant_transfers",
            doc! { "booking_id": 1, "created_at": -1 },
            false,
        ),
    ] {
        let model = if unique {
            IndexModel::builder()
                .keys(keys)
                .options(IndexOptions::builder().unique(true).build())
                .build()
        } else {
            IndexModel::builder().keys(keys).build()
        };
        db.collection::<Document>(collection)
            .create_index(model)
            .await
            .map_err(database_error)?;
    }
    Ok(())
}

pub struct GuidePolicyDraft {
    pub reservation_fee_required: bool,
    pub default_reservation_fee: String,
    pub accepted_payment_methods: String,
    pub payment_deadline_hours: i32,
    pub balance_settlement_terms: String,
    pub cancellation_deadline_hours: i32,
    pub cancellation_policy: String,
    pub refund_conditions: String,
    pub rescheduling_conditions: String,
    pub participant_transfer_allowed: bool,
    pub participant_transfer_policy: String,
    pub no_show_policy: String,
    pub additional_instructions: String,
    pub payment_instructions: String,
    pub messenger_url: String,
}

fn policy_view(doc: &Document, include_private: bool) -> Value {
    let mut value = json!({
        "version": doc.get_i32("version").unwrap_or(1),
        "reservation_fee_required": doc.get_bool("reservation_fee_required").unwrap_or(false),
        "default_reservation_fee_cents": doc.get_i64("default_reservation_fee_cents").unwrap_or(0),
        "accepted_payment_methods": doc.get_str("accepted_payment_methods").unwrap_or(""),
        "payment_deadline_hours": doc.get_i32("payment_deadline_hours").unwrap_or(48),
        "balance_settlement_terms": doc.get_str("balance_settlement_terms").unwrap_or(""),
        "cancellation_deadline_hours": doc.get_i32("cancellation_deadline_hours").unwrap_or(24),
        "cancellation_policy": doc.get_str("cancellation_policy").unwrap_or(""),
        "refund_conditions": doc.get_str("refund_conditions").unwrap_or(""),
        "rescheduling_conditions": doc.get_str("rescheduling_conditions").unwrap_or(""),
        "participant_transfer_allowed": doc.get_bool("participant_transfer_allowed").unwrap_or(false),
        "participant_transfer_policy": doc.get_str("participant_transfer_policy").unwrap_or(""),
        "no_show_policy": doc.get_str("no_show_policy").unwrap_or(""),
        "additional_instructions": doc.get_str("additional_instructions").unwrap_or(""),
    });
    if include_private {
        value["payment_instructions"] = json!(doc.get_str("payment_instructions").unwrap_or(""));
        value["messenger_url"] = json!(doc.get_str("messenger_url").unwrap_or(""));
    }
    value
}

pub async fn get_guide_policy(guide_id: &str) -> laravel::Result<Value> {
    let db = mongo::database().await?;
    let existing = db
        .collection::<Document>("guide_booking_policies")
        .find_one(doc! { "_id": guide_id })
        .await
        .map_err(database_error)?;
    Ok(existing
        .as_ref()
        .map(|doc| policy_view(doc, true))
        .unwrap_or_else(|| json!(null)))
}

pub async fn save_guide_policy(guide_id: &str, draft: GuidePolicyDraft) -> laravel::Result<Value> {
    let default_fee = price_cents(&draft.default_reservation_fee).ok_or_else(invalid)?;
    if draft.reservation_fee_required && default_fee == 0 {
        return Err(invalid());
    }
    let methods = clean_text(&draft.accepted_payment_methods, 3, 300)?;
    let balance_terms = clean_text(&draft.balance_settlement_terms, 5, 1000)?;
    let cancellation_policy = clean_text(&draft.cancellation_policy, 20, 2000)?;
    let refund_conditions = clean_text(&draft.refund_conditions, 5, 2000)?;
    let rescheduling_conditions = clean_text(&draft.rescheduling_conditions, 5, 2000)?;
    let transfer_policy = clean_text(&draft.participant_transfer_policy, 0, 1000)?;
    let no_show_policy = clean_text(&draft.no_show_policy, 5, 1000)?;
    let additional_instructions = clean_text(&draft.additional_instructions, 0, 1000)?;
    let payment_instructions = clean_text(&draft.payment_instructions, 0, 2000)?;
    let messenger = draft.messenger_url.trim().to_owned();
    if !messenger.is_empty() && !form_rules::valid_messenger_url(&messenger) {
        return Err(invalid());
    }
    if !(1..=168).contains(&draft.payment_deadline_hours) || !(0..=168).contains(&draft.cancellation_deadline_hours) {
        return Err(invalid());
    }

    let db = mongo::database().await?;
    ensure_phase4_indexes(&db).await?;
    let client = mongo::client().await?;
    let mut session = client.start_session().await.map_err(database_error)?;
    session.start_transaction().await.map_err(database_error)?;

    let outcome = async {
        let old = db
            .collection::<Document>("guide_booking_policies")
            .find_one(doc! { "_id": guide_id })
            .session(&mut session)
            .await
            .map_err(database_error)?;
        let version = old.as_ref().and_then(|item| item.get_i32("version").ok()).unwrap_or(0) + 1;
        let instructions_changed = old.as_ref().is_some_and(|prev| {
            prev.get_str("payment_instructions").unwrap_or("") != payment_instructions
                || prev.get_str("messenger_url").unwrap_or("") != messenger
        });
        let timestamp = now();
        let policy_doc = doc! {
            "guide_id": guide_id,
            "version": version,
            "reservation_fee_required": draft.reservation_fee_required,
            "default_reservation_fee_cents": if draft.reservation_fee_required { default_fee } else { 0 },
            "accepted_payment_methods": &methods,
            "payment_deadline_hours": draft.payment_deadline_hours,
            "balance_settlement_terms": &balance_terms,
            "cancellation_deadline_hours": draft.cancellation_deadline_hours,
            "cancellation_policy": &cancellation_policy,
            "refund_conditions": &refund_conditions,
            "rescheduling_conditions": &rescheduling_conditions,
            "participant_transfer_allowed": draft.participant_transfer_allowed,
            "participant_transfer_policy": &transfer_policy,
            "no_show_policy": &no_show_policy,
            "additional_instructions": &additional_instructions,
            "payment_instructions": &payment_instructions,
            "messenger_url": &messenger,
            "updated_at": timestamp,
        };
        db.collection::<Document>("guide_booking_policies")
            .update_one(
                doc! { "_id": guide_id },
                doc! { "$set": policy_doc.clone(), "$setOnInsert": { "created_at": timestamp } },
            )
            .upsert(true)
            .session(&mut session)
            .await
            .map_err(database_error)?;

        let mut version_doc = policy_doc.clone();
        version_doc.insert("_id", format!("{guide_id}:v{version}"));
        version_doc.insert("created_at", timestamp);
        db.collection::<Document>("booking_policy_versions")
            .insert_one(version_doc)
            .session(&mut session)
            .await
            .map_err(database_error)?;

        db.collection::<Document>("audit_logs")
            .insert_one(doc! {
                "actor_id": guide_id,
                "action": if instructions_changed { "guide_payment_instructions_updated" } else { "guide_booking_policy_saved" },
                "resource": format!("{guide_id}:v{version}"),
                "created_at": timestamp,
            })
            .session(&mut session)
            .await
            .map_err(database_error)?;

        let mut affected = Vec::new();
        if instructions_changed {
            let mut cursor = db
                .collection::<Document>("tourist_bookings")
                .find(doc! { "guide_id": guide_id, "status": "accepted_awaiting_payment" })
                .session(&mut session)
                .await
                .map_err(database_error)?;
            while cursor.advance(&mut session).await.map_err(database_error)? {
                affected.push(cursor.deserialize_current().map_err(database_error)?);
            }
        }
        Ok::<_, laravel::Error>((policy_doc, version, affected))
    }
    .await;

    match outcome {
        Ok((saved, version, affected)) => {
            commit(&mut session).await?;
            for booking in affected {
                booking_notice(
                    &booking,
                    &format!("payment-instructions-v{version}"),
                    notifications::BookingNoticeKind::PaymentInstructionsUpdated,
                    "Your guide updated their external payment instructions. Review the updated details in My Bookings.",
                )
                .await;
            }
            Ok(policy_view(&saved, true))
        }
        Err(error) => {
            let _ = session.abort_transaction().await;
            Err(error)
        }
    }
}

#[derive(Clone)]
pub struct TransportOptionDraft {
    pub mode: String,
    pub available: bool,
    pub fee: String,
    pub capacity: i32,
    pub pickup_location_note: String,
    pub meeting_point: String,
    pub pickup_time: String,
    pub instructions: String,
    pub shared_for_joiners: bool,
}

fn transport_view(doc: &Document) -> Value {
    json!({
        "mode": doc.get_str("mode").unwrap_or("own"),
        "available": doc.get_bool("available").unwrap_or(false),
        "fee_cents": doc.get_i64("fee_cents").unwrap_or(0),
        "capacity": doc.get_i32("capacity").unwrap_or(0),
        "pickup_location_note": doc.get_str("pickup_location_note").unwrap_or(""),
        "meeting_point": doc.get_str("meeting_point").unwrap_or(""),
        "pickup_time": doc.get_str("pickup_time").unwrap_or(""),
        "instructions": doc.get_str("instructions").unwrap_or(""),
        "shared_for_joiners": doc.get_bool("shared_for_joiners").unwrap_or(false),
    })
}

pub async fn get_guide_transportation(guide_id: &str) -> laravel::Result<Vec<Value>> {
    let db = mongo::database().await?;
    let mut cursor = db
        .collection::<Document>("transportation_options")
        .find(doc! { "guide_id": guide_id })
        .sort(doc! { "mode": 1 })
        .await
        .map_err(database_error)?;
    let mut items = Vec::new();
    while cursor.advance().await.map_err(database_error)? {
        items.push(transport_view(&cursor.deserialize_current().map_err(database_error)?));
    }
    Ok(items)
}

pub async fn save_guide_transportation(
    guide_id: &str,
    options: Vec<TransportOptionDraft>,
) -> laravel::Result<Vec<Value>> {
    if options.is_empty() || options.len() > 4 {
        return Err(invalid());
    }
    let db = mongo::database().await?;
    ensure_phase4_indexes(&db).await?;
    let mut saved_views = Vec::new();
    for item in options {
        if !TRANSPORT_MODES.contains(&item.mode.as_str()) {
            return Err(invalid());
        }
        let fee_cents = if item.mode == "own" {
            0
        } else {
            price_cents(&item.fee).ok_or_else(invalid)?
        };
        if !(0..=100).contains(&item.capacity) {
            return Err(invalid());
        }
        if item.mode != "own" && item.available && item.capacity < 1 {
            return Err(invalid());
        }
        let pickup_note = clean_text(&item.pickup_location_note, 0, 200)?;
        let meeting_point = clean_text(&item.meeting_point, 0, 200)?;
        let instructions = clean_text(&item.instructions, 0, 500)?;
        let pickup_time = item.pickup_time.trim().to_owned();
        if !pickup_time.is_empty() && NaiveTime::parse_from_str(&pickup_time, "%H:%M").is_err() {
            return Err(invalid());
        }
        let id = format!("{guide_id}:{}", item.mode);
        let doc = doc! {
            "guide_id": guide_id,
            "mode": &item.mode,
            "available": if item.mode == "own" { true } else { item.available },
            "fee_cents": fee_cents,
            "capacity": item.capacity,
            "pickup_location_note": &pickup_note,
            "meeting_point": &meeting_point,
            "pickup_time": &pickup_time,
            "instructions": &instructions,
            "shared_for_joiners": item.shared_for_joiners,
            "updated_at": now(),
        };
        db.collection::<Document>("transportation_options")
            .update_one(
                doc! { "_id": &id },
                doc! { "$set": doc.clone(), "$setOnInsert": { "created_at": now() } },
            )
            .upsert(true)
            .await
            .map_err(database_error)?;
        saved_views.push(transport_view(&doc));
    }
    db.collection::<Document>("audit_logs")
        .insert_one(doc! {
            "actor_id": guide_id,
            "action": "guide_transportation_saved",
            "resource": guide_id,
            "created_at": now(),
        })
        .await
        .map_err(database_error)?;
    Ok(saved_views)
}

pub(crate) async fn public_policy_for_offer(
    db: &Database,
    guide_id: &str,
    offer: &Document,
    session: &mut ClientSession,
) -> laravel::Result<Value> {
    if let Some(policy) = db
        .collection::<Document>("guide_booking_policies")
        .find_one(doc! { "_id": guide_id })
        .session(session)
        .await
        .map_err(database_error)?
    {
        return Ok(policy_view(&policy, false));
    }
    let fee = offer.get_i64("reservation_fee_cents").unwrap_or(0);
    Ok(json!({
        "version": offer.get_i32("version").unwrap_or(1),
        "reservation_fee_required": fee > 0,
        "default_reservation_fee_cents": fee,
        "accepted_payment_methods": "Direct arrangement with guide",
        "payment_deadline_hours": 48,
        "balance_settlement_terms": "Settle remaining balance directly with the guide as agreed.",
        "cancellation_deadline_hours": offer.get_i32("cancellation_cutoff_hours").unwrap_or(24),
        "cancellation_policy": offer.get_str("cancellation_policy").unwrap_or(""),
        "refund_conditions": "Refunds for external payments follow the guide's disclosed cancellation policy.",
        "rescheduling_conditions": "Rescheduling requires mutual agreement and guide availability.",
        "participant_transfer_allowed": false,
        "participant_transfer_policy": "",
        "no_show_policy": "No-shows are recorded by the guide under the accepted booking terms.",
        "additional_instructions": "",
    }))
}

pub(crate) async fn public_transport_for_guide(
    db: &Database,
    guide_id: &str,
    session: &mut ClientSession,
) -> laravel::Result<Vec<Value>> {
    let mut cursor = db
        .collection::<Document>("transportation_options")
        .find(doc! { "guide_id": guide_id, "available": true })
        .sort(doc! { "mode": 1 })
        .session(&mut *session)
        .await
        .map_err(database_error)?;
    let mut items = Vec::new();
    while cursor.advance(&mut *session).await.map_err(database_error)? {
        items.push(transport_view(&cursor.deserialize_current().map_err(database_error)?));
    }
    if items.is_empty() {
        items.push(json!({
            "mode": "own",
            "available": true,
            "fee_cents": 0,
            "capacity": 100,
            "pickup_location_note": "",
            "meeting_point": "",
            "pickup_time": "",
            "instructions": "Arrange your own travel to the meeting point.",
            "shared_for_joiners": false,
        }));
    }
    Ok(items)
}

pub fn transport_fee_for_booking(
    option_fee_cents: i64,
    mode: &str,
    tour_type: &str,
    shared_for_joiners: bool,
    participants: i32,
) -> Option<i64> {
    if mode == "own" || option_fee_cents <= 0 {
        return Some(0);
    }
    if tour_type == "joiners" && shared_for_joiners {
        option_fee_cents.checked_mul(i64::from(participants))
    } else {
        Some(option_fee_cents)
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) async fn prepare_booking_snapshots(
    db: &Database,
    guide_id: &str,
    offer: &Document,
    itinerary: &Document,
    tour_type: &str,
    requested_mode: &str,
    participants: i32,
    requested_pickup: &str,
    session: &mut ClientSession,
) -> laravel::Result<(Document, Document, i64, i64, i32, String)> {
    let policy_opt = db
        .collection::<Document>("guide_booking_policies")
        .find_one(doc! { "_id": guide_id })
        .session(&mut *session)
        .await
        .map_err(database_error)?;

    let offer_fee = offer.get_i64("reservation_fee_cents").unwrap_or(0);
    let (policy_snapshot, reservation_fee, cutoff_hours, policy_text) = if let Some(policy) = policy_opt {
        let fee_required = policy.get_bool("reservation_fee_required").unwrap_or(offer_fee > 0);
        let fee = if !fee_required {
            0
        } else if offer_fee > 0 {
            offer_fee
        } else {
            policy.get_i64("default_reservation_fee_cents").unwrap_or(0)
        };
        let cutoff = policy
            .get_i32("cancellation_deadline_hours")
            .unwrap_or_else(|_| offer.get_i32("cancellation_cutoff_hours").unwrap_or(24));
        let text = policy
            .get_str("cancellation_policy")
            .ok()
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| offer.get_str("cancellation_policy").unwrap_or(""))
            .to_owned();
        let snap = doc! {
            "version": policy.get_i32("version").unwrap_or(1),
            "accepted_at": now(),
            "reservation_fee_required": fee > 0,
            "reservation_fee_cents": fee,
            "accepted_payment_methods": policy.get_str("accepted_payment_methods").unwrap_or(""),
            "payment_deadline_hours": policy.get_i32("payment_deadline_hours").unwrap_or(48),
            "balance_settlement_terms": policy.get_str("balance_settlement_terms").unwrap_or(""),
            "cancellation_deadline_hours": cutoff,
            "cancellation_policy": &text,
            "refund_conditions": policy.get_str("refund_conditions").unwrap_or(""),
            "rescheduling_conditions": policy.get_str("rescheduling_conditions").unwrap_or(""),
            "participant_transfer_allowed": policy.get_bool("participant_transfer_allowed").unwrap_or(false),
            "participant_transfer_policy": policy.get_str("participant_transfer_policy").unwrap_or(""),
            "no_show_policy": policy.get_str("no_show_policy").unwrap_or(""),
            "additional_instructions": policy.get_str("additional_instructions").unwrap_or(""),
        };
        (snap, fee, cutoff, text)
    } else {
        let cutoff = offer.get_i32("cancellation_cutoff_hours").unwrap_or(24);
        let text = offer.get_str("cancellation_policy").unwrap_or("").to_owned();
        let snap = doc! {
            "version": offer.get_i32("version").unwrap_or(1),
            "accepted_at": now(),
            "reservation_fee_required": offer_fee > 0,
            "reservation_fee_cents": offer_fee,
            "accepted_payment_methods": "Direct arrangement with guide",
            "payment_deadline_hours": 48_i32,
            "balance_settlement_terms": "Settle remaining balance directly with the guide as agreed.",
            "cancellation_deadline_hours": cutoff,
            "cancellation_policy": &text,
            "refund_conditions": "Refunds for external payments follow the accepted cancellation policy.",
            "rescheduling_conditions": "Rescheduling requires mutual agreement and guide availability.",
            "participant_transfer_allowed": false,
            "participant_transfer_policy": "",
            "no_show_policy": "No-shows follow the accepted booking policy.",
            "additional_instructions": "",
        };
        (snap, offer_fee, cutoff, text)
    };

    let configured_count = db
        .collection::<Document>("transportation_options")
        .count_documents(doc! { "guide_id": guide_id })
        .session(&mut *session)
        .await
        .map_err(database_error)?;

    let transport_opt = db
        .collection::<Document>("transportation_options")
        .find_one(doc! { "_id": format!("{guide_id}:{requested_mode}") })
        .session(&mut *session)
        .await
        .map_err(database_error)?;

    let (transport_fee, capacity, meeting_point, pickup_time, instructions, shared) = if configured_count > 0 {
        if requested_mode == "own" && transport_opt.is_none() {
            (
                0_i64,
                100,
                itinerary.get_str("meeting_point").unwrap_or("").to_owned(),
                String::new(),
                String::new(),
                false,
            )
        } else {
            let opt = transport_opt.ok_or_else(invalid)?;
            if !opt.get_bool("available").unwrap_or(false) {
                return Err(conflict());
            }
            let cap = opt.get_i32("capacity").unwrap_or(0);
            if requested_mode != "own" && cap > 0 && participants > cap {
                return Err(invalid());
            }
            let shared = opt.get_bool("shared_for_joiners").unwrap_or(false);
            let fee = transport_fee_for_booking(
                opt.get_i64("fee_cents").unwrap_or(0),
                requested_mode,
                tour_type,
                shared,
                participants,
            )
            .ok_or_else(invalid)?;
            let mp = opt
                .get_str("meeting_point")
                .ok()
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| itinerary.get_str("meeting_point").unwrap_or(""))
                .to_owned();
            (
                fee,
                cap,
                mp,
                opt.get_str("pickup_time").unwrap_or("").to_owned(),
                opt.get_str("instructions").unwrap_or("").to_owned(),
                shared,
            )
        }
    } else {
        (
            0_i64,
            100,
            itinerary.get_str("meeting_point").unwrap_or("").to_owned(),
            String::new(),
            String::new(),
            false,
        )
    };

    let transport_doc = doc! {
        "mode": requested_mode,
        "fee_cents": transport_fee,
        "capacity": capacity,
        "requested_pickup_location": requested_pickup,
        "designated_meeting_point": meeting_point,
        "pickup_time": pickup_time,
        "instructions": instructions,
        "shared_for_joiners": shared && tour_type == "joiners",
        "status": if requested_mode == "own" { "self_arranged" } else { "requested" },
        "confirmed_by_guide": false,
        "updated_at": now(),
    };

    Ok((
        policy_snapshot,
        transport_doc,
        transport_fee,
        reservation_fee,
        cutoff_hours,
        policy_text,
    ))
}

pub async fn enrich_booking_view(db: &Database, booking: &Document, role: &str) -> laravel::Result<Value> {
    let mut view = booking_view(booking);
    let booking_id = booking.get_str("_id").unwrap_or("");
    let guide_id = booking.get_str("guide_id").unwrap_or("");
    let status = booking.get_str("status").unwrap_or("");

    let can_see_payment_contact = role == "guide"
        || (role == "tourist"
            && matches!(
                status,
                "accepted_awaiting_payment" | "confirmed" | "completed" | "cancelled"
            ));
    if can_see_payment_contact {
        let policy = db
            .collection::<Document>("guide_booking_policies")
            .find_one(doc! { "_id": guide_id })
            .await
            .map_err(database_error)?;
        let profile = db
            .collection::<Document>("guide_profiles")
            .find_one(doc! { "user_id": guide_id })
            .await
            .map_err(database_error)?;
        let instructions = policy
            .as_ref()
            .and_then(|doc| doc.get_str("payment_instructions").ok())
            .unwrap_or("");
        let messenger = policy
            .as_ref()
            .and_then(|doc| doc.get_str("messenger_url").ok())
            .filter(|url| !url.is_empty() && form_rules::valid_messenger_url(url))
            .or_else(|| {
                profile
                    .as_ref()
                    .and_then(|doc| doc.get_str("messenger_url").ok())
                    .filter(|url| !url.is_empty() && form_rules::valid_messenger_url(url))
            })
            .unwrap_or("");
        view["payment_instructions"] = json!(instructions);
        view["guide_messenger_url"] = json!(messenger);
    }

    let mut payment_cursor = db
        .collection::<Document>("external_payments")
        .find(doc! { "booking_id": booking_id })
        .sort(doc! { "created_at": -1 })
        .limit(30)
        .await
        .map_err(database_error)?;
    let mut payments = Vec::new();
    while payment_cursor.advance().await.map_err(database_error)? {
        let p = payment_cursor.deserialize_current().map_err(database_error)?;
        payments.push(json!({
            "id": p.get_str("_id").unwrap_or(""),
            "amount_cents": p.get_i64("amount_cents").unwrap_or(0),
            "payment_date": p.get_str("payment_date").unwrap_or(""),
            "payment_method": p.get_str("payment_method").unwrap_or(""),
            "payment_reference": p.get_str("payment_reference").unwrap_or(""),
            "payment_type": p.get_str("payment_type").unwrap_or(""),
            "reported_by": p.get_str("reported_by").unwrap_or(""),
            "verification_status": p.get_str("verification_status").unwrap_or(""),
            "remarks": p.get_str("remarks").unwrap_or(""),
            "created_at": p.get_datetime("created_at").ok().map(|d| d.to_string()),
        }));
    }
    view["external_payments"] = Value::Array(payments);

    if let Some(refund) = db
        .collection::<Document>("refund_resolutions")
        .find_one(doc! { "_id": booking_id })
        .await
        .map_err(database_error)?
    {
        view["refund_resolution"] = json!({
            "status": refund.get_str("status").unwrap_or("not_applicable"),
            "reason": refund.get_str("reason").unwrap_or(""),
            "applicable_policy": refund.get_str("applicable_policy").unwrap_or(""),
            "reported_amount_cents": refund.get_i64("reported_amount_cents").unwrap_or(0),
            "reported_date": refund.get_str("reported_date").unwrap_or(""),
            "notes": refund.get_str("notes").unwrap_or(""),
            "tourist_acknowledged": refund.get_bool("tourist_acknowledged").unwrap_or(false),
            "tourist_dispute_reason": refund.get_str("tourist_dispute_reason").unwrap_or(""),
        });
    }

    if let Some(proposal) = db
        .collection::<Document>("rescheduling_proposals")
        .find_one(doc! { "booking_id": booking_id, "status": "pending_tourist" })
        .await
        .map_err(database_error)?
    {
        view["reschedule_proposal"] = json!({
            "id": proposal.get_str("_id").unwrap_or(""),
            "proposed_date": proposal.get_str("proposed_date").unwrap_or(""),
            "proposed_time": proposal.get_str("proposed_time").unwrap_or(""),
            "reason": proposal.get_str("reason").unwrap_or(""),
            "meeting_point": proposal.get_str("meeting_point").unwrap_or(""),
            "transportation_note": proposal.get_str("transportation_note").unwrap_or(""),
            "itinerary_note": proposal.get_str("itinerary_note").unwrap_or(""),
            "status": proposal.get_str("status").unwrap_or(""),
        });
    }

    if let Some(transfer) = db
        .collection::<Document>("participant_transfers")
        .find_one(doc! { "booking_id": booking_id, "status": "pending_guide" })
        .await
        .map_err(database_error)?
    {
        view["pending_transfer"] = json!({
            "id": transfer.get_str("_id").unwrap_or(""),
            "replacement_name": transfer.get_str("replacement_name").unwrap_or(""),
            "replacement_email": transfer.get_str("replacement_email").unwrap_or(""),
            "replacement_phone": transfer.get_str("replacement_phone").unwrap_or(""),
            "notes": transfer.get_str("notes").unwrap_or(""),
            "status": transfer.get_str("status").unwrap_or(""),
        });
    }

    if let Some(no_show) = db
        .collection::<Document>("no_show_records")
        .find_one(doc! { "_id": booking_id })
        .await
        .map_err(database_error)?
    {
        view["no_show_record"] = json!({
            "no_show_date": no_show.get_str("no_show_date").unwrap_or(""),
            "participant_summary": no_show.get_str("participant_summary").unwrap_or(""),
            "reason": no_show.get_str("reason").unwrap_or(""),
            "applicable_policy": no_show.get_str("applicable_policy").unwrap_or(""),
            "status": no_show.get_str("status").unwrap_or(""),
            "tourist_dispute_reason": no_show.get_str("tourist_dispute_reason").unwrap_or(""),
        });
    }

    if let Some(review) = db
        .collection::<Document>("reviews")
        .find_one(doc! { "booking_id": booking_id })
        .await
        .map_err(database_error)?
    {
        view["review"] = json!({
            "id": review.get_str("_id").unwrap_or(""),
            "rating": review.get_i32("rating").unwrap_or(0),
            "comment": review.get_str("comment").unwrap_or(""),
            "status": review.get_str("status").unwrap_or("published"),
            "edit_count": review.get_i32("edit_count").unwrap_or(0),
        });
    }

    Ok(view)
}

pub struct TransportConfirmationDraft {
    pub confirmed: bool,
    pub pickup_location: String,
    pub designated_meeting_point: String,
    pub pickup_time: String,
    pub instructions: String,
    pub additional_charges: Option<String>,
    pub additional_charges_note: Option<String>,
}

pub async fn confirm_booking_transportation(
    guide_id: &str,
    booking_id: &str,
    draft: TransportConfirmationDraft,
) -> laravel::Result<Value> {
    if !valid_object_id(booking_id) {
        return Err(invalid());
    }
    let pickup = clean_text(&draft.pickup_location, 0, 200)?;
    let meeting = clean_text(&draft.designated_meeting_point, 0, 200)?;
    let instructions = clean_text(&draft.instructions, 0, 500)?;
    let pickup_time = draft.pickup_time.trim().to_owned();
    if !pickup_time.is_empty() && NaiveTime::parse_from_str(&pickup_time, "%H:%M").is_err() {
        return Err(invalid());
    }
    let extra_cents = match draft.additional_charges.as_deref().map(str::trim) {
        None | Some("") => None,
        Some(raw) => Some(price_cents(raw).ok_or_else(invalid)?),
    };
    let extra_note = clean_text(draft.additional_charges_note.as_deref().unwrap_or(""), 0, 200)?;

    let db = mongo::database().await?;
    let client = mongo::client().await?;
    let mut session = client.start_session().await.map_err(database_error)?;
    session.start_transaction().await.map_err(database_error)?;

    let result = async {
        let booking = db
            .collection::<Document>("tourist_bookings")
            .find_one(doc! { "_id": booking_id, "guide_id": guide_id })
            .session(&mut session)
            .await
            .map_err(database_error)?
            .ok_or_else(|| laravel::abort(404))?;
        let status = booking.get_str("status").unwrap_or("");
        if !matches!(status, "pending" | "accepted_awaiting_payment" | "confirmed") {
            return Err(conflict());
        }
        let mode = booking.get_str("transportation").unwrap_or("own");
        let existing_arr = booking
            .get_document("transportation_arrangement")
            .cloned()
            .unwrap_or_else(|_| doc! { "mode": mode, "fee_cents": 0_i64, "capacity": 100 });
        let arr_status = if mode == "own" {
            "self_arranged"
        } else if draft.confirmed {
            "confirmed"
        } else {
            "requested"
        };
        let mut next_arr = existing_arr;
        next_arr.insert("requested_pickup_location", &pickup);
        next_arr.insert("designated_meeting_point", &meeting);
        next_arr.insert("pickup_time", &pickup_time);
        next_arr.insert("instructions", &instructions);
        next_arr.insert("status", arr_status);
        next_arr.insert("confirmed_by_guide", draft.confirmed && mode != "own");
        next_arr.insert("updated_at", now());

        let mut updates = doc! {
            "pickup_location": &pickup,
            "transportation_arrangement": next_arr.clone(),
            "updated_at": now(),
        };

        if let Some(extra) = extra_cents {
            let base = booking
                .get_i64("base_price_cents")
                .unwrap_or_else(|_| booking.get_i64("price_cents").unwrap_or(0));
            let tfee = booking.get_i64("transportation_fee_cents").unwrap_or(0);
            let total = base
                .checked_add(tfee)
                .and_then(|sum| sum.checked_add(extra))
                .ok_or_else(invalid)?;
            let paid = booking.get_i64("verified_paid_cents").unwrap_or(0);
            updates.insert("additional_charges_cents", extra);
            updates.insert("additional_charges_note", &extra_note);
            updates.insert("total_price_cents", total);
            updates.insert("price_cents", total);
            updates.insert("remaining_balance_cents", (total - paid).max(0));
            db.collection::<Document>("tour_quotations")
                .update_one(
                    doc! { "_id": booking_id },
                    doc! { "$set": {
                        "additional_charges_cents": extra,
                        "additional_charges_note": &extra_note,
                        "total_price_cents": total,
                        "remaining_balance_cents": (total - paid).max(0),
                        "updated_at": now(),
                    } },
                )
                .session(&mut session)
                .await
                .map_err(database_error)?;
        }

        db.collection::<Document>("tourist_bookings")
            .update_one(doc! { "_id": booking_id }, doc! { "$set": updates.clone() })
            .session(&mut session)
            .await
            .map_err(database_error)?;
        let mut persisted_arr = next_arr;
        persisted_arr.insert("_id", booking_id);
        persisted_arr.insert("booking_id", booking_id);
        persisted_arr.insert("guide_id", guide_id);
        persisted_arr.insert("tourist_id", booking.get_str("tourist_id").unwrap_or(""));
        db.collection::<Document>("transportation_arrangements")
            .update_one(doc! { "_id": booking_id }, doc! { "$set": persisted_arr })
            .upsert(true)
            .session(&mut session)
            .await
            .map_err(database_error)?;
        db.collection::<Document>("audit_logs")
            .insert_one(doc! {
                "actor_id": guide_id,
                "action": "booking_transportation_updated",
                "resource": booking_id,
                "created_at": now(),
            })
            .session(&mut session)
            .await
            .map_err(database_error)?;

        let mut updated_booking = booking;
        updated_booking.extend(updates);
        Ok::<_, laravel::Error>(updated_booking)
    }
    .await;

    match result {
        Ok(booking) => {
            commit(&mut session).await?;
            booking_notice(
                &booking,
                &format!("transport-{}", now().timestamp_millis() / 1000),
                notifications::BookingNoticeKind::TransportationUpdated,
                "Transportation and pickup details for your booking were updated by your guide.",
            )
            .await;
            enrich_booking_view(&db, &booking, "guide").await
        }
        Err(error) => {
            let _ = session.abort_transaction().await;
            Err(error)
        }
    }
}

pub fn derive_external_payment_status(
    total_cents: i64,
    reservation_fee_cents: i64,
    verified_paid_cents: i64,
    has_awaiting_report: bool,
    has_dispute: bool,
) -> &'static str {
    if has_dispute {
        return "disputed";
    }
    if total_cents > 0 && verified_paid_cents >= total_cents {
        return "fully_paid";
    }
    if has_awaiting_report {
        return "awaiting_guide_verification";
    }
    if verified_paid_cents > 0 {
        if reservation_fee_cents > 0 && verified_paid_cents == reservation_fee_cents {
            return "reservation_paid";
        }
        return "partially_paid";
    }
    "unpaid"
}

pub struct TouristPaymentReport {
    pub amount: String,
    pub payment_date: String,
    pub payment_method: String,
    pub payment_reference: String,
    pub payment_type: String,
    pub remarks: String,
}

pub async fn report_tourist_payment(
    tourist_id: &str,
    booking_id: &str,
    report: TouristPaymentReport,
) -> laravel::Result<Value> {
    if !valid_object_id(booking_id) || !matches!(report.payment_type.as_str(), "reservation_fee" | "balance") {
        return Err(invalid());
    }
    let amount = price_cents(&report.amount).ok_or_else(invalid)?;
    if amount <= 0 || local_dates(&report.payment_date, 1).is_err() {
        return Err(invalid());
    }
    let method = clean_text(&report.payment_method, 2, 80)?;
    let reference = clean_text(&report.payment_reference, 0, 120)?;
    let remarks = clean_text(&report.remarks, 0, 500)?;

    let db = mongo::database().await?;
    ensure_phase4_indexes(&db).await?;
    let client = mongo::client().await?;
    let mut session = client.start_session().await.map_err(database_error)?;
    session.start_transaction().await.map_err(database_error)?;

    let result = async {
        let booking = db
            .collection::<Document>("tourist_bookings")
            .find_one(doc! { "_id": booking_id, "tourist_id": tourist_id })
            .session(&mut session)
            .await
            .map_err(database_error)?
            .ok_or_else(|| laravel::abort(404))?;
        let status = booking.get_str("status").unwrap_or("");
        if !matches!(status, "accepted_awaiting_payment" | "confirmed") {
            return Err(conflict());
        }
        let total = booking
            .get_i64("total_price_cents")
            .unwrap_or_else(|_| booking.get_i64("price_cents").unwrap_or(0));
        if total > 0 && amount > total * 2 {
            return Err(invalid());
        }
        let payment_id = new_id();
        let created = now();
        db.collection::<Document>("external_payments")
            .insert_one(doc! {
                "_id": &payment_id,
                "booking_id": booking_id,
                "guide_id": booking.get_str("guide_id").unwrap_or(""),
                "tourist_id": tourist_id,
                "amount_cents": amount,
                "payment_date": &report.payment_date,
                "payment_method": &method,
                "payment_reference": &reference,
                "payment_type": &report.payment_type,
                "reported_by": "tourist",
                "verification_status": "awaiting_guide_verification",
                "remarks": &remarks,
                "created_at": created,
                "updated_at": created,
            })
            .session(&mut session)
            .await
            .map_err(database_error)?;

        let old_ext = booking
            .get_str("external_payment_status")
            .unwrap_or("unpaid")
            .to_owned();
        db.collection::<Document>("tourist_bookings")
            .update_one(
                doc! { "_id": booking_id },
                doc! { "$set": { "external_payment_status": "awaiting_guide_verification", "updated_at": created } },
            )
            .session(&mut session)
            .await
            .map_err(database_error)?;
        db.collection::<Document>("payment_status_history")
            .insert_one(doc! {
                "booking_id": booking_id,
                "payment_id": &payment_id,
                "actor_id": tourist_id,
                "actor_role": "tourist",
                "from": &old_ext,
                "to": "awaiting_guide_verification",
                "remarks": &remarks,
                "created_at": created,
            })
            .session(&mut session)
            .await
            .map_err(database_error)?;
        db.collection::<Document>("audit_logs")
            .insert_one(doc! {
                "actor_id": tourist_id,
                "action": "tourist_payment_reported",
                "resource": booking_id,
                "created_at": created,
            })
            .session(&mut session)
            .await
            .map_err(database_error)?;

        let mut updated = booking;
        updated.insert("external_payment_status", "awaiting_guide_verification");
        Ok::<_, laravel::Error>((updated, payment_id))
    }
    .await;

    match result {
        Ok((booking, payment_id)) => {
            commit(&mut session).await?;
            booking_notice(
                &booking,
                &format!("payment-reported-{payment_id}"),
                notifications::BookingNoticeKind::PaymentReported,
                "The tourist reported an external payment. Guide verification is required before the payment is counted.",
            )
            .await;
            enrich_booking_view(&db, &booking, "tourist").await
        }
        Err(error) => {
            let _ = session.abort_transaction().await;
            Err(error)
        }
    }
}

pub struct GuidePaymentDecision {
    pub payment_id: Option<String>,
    pub amount: Option<String>,
    pub payment_date: Option<String>,
    pub payment_method: Option<String>,
    pub payment_reference: Option<String>,
    pub payment_type: Option<String>,
    pub verification_status: String,
    pub remarks: String,
}

pub async fn record_guide_payment(
    guide_id: &str,
    booking_id: &str,
    input: GuidePaymentDecision,
) -> laravel::Result<Value> {
    if !valid_object_id(booking_id)
        || !matches!(input.verification_status.as_str(), "verified" | "declined" | "disputed")
    {
        return Err(invalid());
    }
    let remarks = clean_text(&input.remarks, 0, 500)?;
    if matches!(input.verification_status.as_str(), "declined" | "disputed") && remarks.chars().count() < 5 {
        return Err(invalid());
    }

    let db = mongo::database().await?;
    ensure_phase4_indexes(&db).await?;
    let client = mongo::client().await?;
    let mut session = client.start_session().await.map_err(database_error)?;
    session.start_transaction().await.map_err(database_error)?;

    let result = async {
        let booking = db
            .collection::<Document>("tourist_bookings")
            .find_one(doc! { "_id": booking_id, "guide_id": guide_id })
            .session(&mut session)
            .await
            .map_err(database_error)?
            .ok_or_else(|| laravel::abort(404))?;
        let current_status = parse_status(booking.get_str("status").map_err(|_| invalid())?).ok_or_else(invalid)?;
        if !matches!(
            current_status,
            BookingStatus::AcceptedAwaitingPayment | BookingStatus::Confirmed
        ) {
            return Err(conflict());
        }

        let created = now();
        let payment_id = if let Some(existing_id) = input.payment_id.as_deref().filter(|s| !s.is_empty()) {
            if !valid_object_id(existing_id) {
                return Err(invalid());
            }
            let updated = db
                .collection::<Document>("external_payments")
                .update_one(
                    doc! { "_id": existing_id, "booking_id": booking_id },
                    doc! { "$set": {
                        "verification_status": &input.verification_status,
                        "verified_by": guide_id,
                        "remarks": &remarks,
                        "updated_at": created,
                    } },
                )
                .session(&mut session)
                .await
                .map_err(database_error)?;
            if updated.matched_count != 1 {
                return Err(laravel::abort(404));
            }
            existing_id.to_owned()
        } else {
            let amount = price_cents(input.amount.as_deref().ok_or_else(invalid)?).ok_or_else(invalid)?;
            let date = input.payment_date.as_deref().ok_or_else(invalid)?;
            if amount <= 0 || local_dates(date, 1).is_err() {
                return Err(invalid());
            }
            let method = clean_text(input.payment_method.as_deref().ok_or_else(invalid)?, 2, 80)?;
            let reference = clean_text(input.payment_reference.as_deref().unwrap_or(""), 0, 120)?;
            let ptype = input.payment_type.as_deref().unwrap_or("reservation_fee");
            if !matches!(ptype, "reservation_fee" | "balance") {
                return Err(invalid());
            }
            let id = new_id();
            db.collection::<Document>("external_payments")
                .insert_one(doc! {
                    "_id": &id,
                    "booking_id": booking_id,
                    "guide_id": guide_id,
                    "tourist_id": booking.get_str("tourist_id").unwrap_or(""),
                    "amount_cents": amount,
                    "payment_date": date,
                    "payment_method": &method,
                    "payment_reference": &reference,
                    "payment_type": ptype,
                    "reported_by": "guide",
                    "verified_by": guide_id,
                    "verification_status": &input.verification_status,
                    "remarks": &remarks,
                    "created_at": created,
                    "updated_at": created,
                })
                .session(&mut session)
                .await
                .map_err(database_error)?;
            id
        };

        let mut cursor = db
            .collection::<Document>("external_payments")
            .find(doc! { "booking_id": booking_id })
            .session(&mut session)
            .await
            .map_err(database_error)?;
        let mut verified_sum = 0_i64;
        let mut has_awaiting = false;
        let mut has_dispute = input.verification_status == "disputed";
        while cursor.advance(&mut session).await.map_err(database_error)? {
            let rec = cursor.deserialize_current().map_err(database_error)?;
            match rec.get_str("verification_status").unwrap_or("") {
                "verified" => {
                    verified_sum = verified_sum
                        .checked_add(rec.get_i64("amount_cents").unwrap_or(0))
                        .ok_or_else(invalid)?;
                }
                "awaiting_guide_verification" => has_awaiting = true,
                "disputed" => has_dispute = true,
                _ => {}
            }
        }

        let total = booking
            .get_i64("total_price_cents")
            .unwrap_or_else(|_| booking.get_i64("price_cents").unwrap_or(0));
        let reservation_fee = booking.get_i64("reservation_fee_cents").unwrap_or(0);
        let remaining = (total - verified_sum).max(0);
        let next_ext = derive_external_payment_status(
            total,
            reservation_fee,
            verified_sum,
            has_awaiting,
            has_dispute || input.verification_status == "declined" && verified_sum == 0,
        );

        let mut updates = doc! {
            "verified_paid_cents": verified_sum,
            "remaining_balance_cents": remaining,
            "external_payment_status": next_ext,
            "updated_at": created,
        };

        let mut newly_confirmed = false;
        if current_status == BookingStatus::AcceptedAwaitingPayment
            && input.verification_status == "verified"
            && verified_sum >= reservation_fee
        {
            approved_guide(&db, guide_id, &mut session).await?;
            if booking
                .get_datetime("expires_at")
                .is_ok_and(|deadline| deadline <= &now())
            {
                return Err(conflict());
            }
            if let Ok(departure_id) = booking.get_str("departure_id") {
                let departure = db
                    .collection::<Document>("tour_departures")
                    .find_one(doc! { "_id": departure_id, "guide_id": guide_id })
                    .session(&mut session)
                    .await
                    .map_err(database_error)?
                    .ok_or_else(|| laravel::abort(404))?;
                if matches!(departure.get_str("status").unwrap_or(""), "cancelled" | "completed")
                    || departure.get_datetime("start_at").map_err(|_| invalid())? <= &now()
                {
                    return Err(conflict());
                }
                adjust_departure(
                    &db,
                    &booking,
                    BookingStatus::AcceptedAwaitingPayment,
                    BookingStatus::Confirmed,
                    &mut session,
                )
                .await?;
            } else if booking.get_str("date").map_err(|_| invalid())? <= philippine_today().as_str() {
                return Err(conflict());
            }
            published_experience(
                &db,
                booking.get_str("experience_slug").map_err(|_| invalid())?,
                &mut session,
            )
            .await?;
            let snapshot_slug = booking
                .get_document("itinerary_snapshot")
                .map_err(|_| invalid())?
                .get_str("slug")
                .map_err(|_| invalid())?;
            published_itinerary(
                &db,
                guide_id,
                booking.get_str("experience_slug").unwrap_or(""),
                snapshot_slug,
                &mut session,
            )
            .await?;

            updates.insert("status", "confirmed");
            updates.insert("payment_status", "verified");
            updates.insert("expires_at", Bson::Null);
            db.collection::<Document>("booking_status_history")
                .insert_one(doc! {
                    "booking_id": booking_id,
                    "actor_id": guide_id,
                    "from": "accepted_awaiting_payment",
                    "to": "confirmed",
                    "reason": &remarks,
                    "created_at": created,
                })
                .session(&mut session)
                .await
                .map_err(database_error)?;
            newly_confirmed = true;
        }

        let old_ext = booking.get_str("external_payment_status").unwrap_or("unpaid");
        let matched = db
            .collection::<Document>("tourist_bookings")
            .update_one(
                doc! { "_id": booking_id, "status": status_name(current_status) },
                doc! { "$set": updates.clone() },
            )
            .session(&mut session)
            .await
            .map_err(database_error)?;
        if matched.matched_count != 1 {
            return Err(conflict());
        }
        db.collection::<Document>("tour_quotations")
            .update_one(
                doc! { "_id": booking_id },
                doc! { "$set": {
                    "verified_paid_cents": verified_sum,
                    "remaining_balance_cents": remaining,
                    "updated_at": created,
                } },
            )
            .session(&mut session)
            .await
            .map_err(database_error)?;
        db.collection::<Document>("payment_status_history")
            .insert_one(doc! {
                "booking_id": booking_id,
                "payment_id": &payment_id,
                "actor_id": guide_id,
                "actor_role": "guide",
                "from": old_ext,
                "to": next_ext,
                "verification_status": &input.verification_status,
                "remarks": &remarks,
                "created_at": created,
            })
            .session(&mut session)
            .await
            .map_err(database_error)?;
        db.collection::<Document>("audit_logs")
            .insert_one(doc! {
                "actor_id": guide_id,
                "action": format!("guide_payment_{}", input.verification_status),
                "resource": booking_id,
                "created_at": created,
            })
            .session(&mut session)
            .await
            .map_err(database_error)?;

        let mut changed = booking;
        changed.extend(updates);
        Ok::<_, laravel::Error>((changed, payment_id, newly_confirmed))
    }
    .await;

    match result {
        Ok((booking, payment_id, newly_confirmed)) => {
            commit(&mut session).await?;
            if input.verification_status == "verified" {
                booking_notice(
                    &booking,
                    &format!("payment-verified-{payment_id}"),
                    notifications::BookingNoticeKind::PaymentVerified,
                    "Your guide recorded and verified an external payment for this booking.",
                )
                .await;
                if newly_confirmed {
                    booking_notice(
                        &booking,
                        "confirmed",
                        notifications::BookingNoticeKind::Confirmed,
                        "Your tour booking is now confirmed.",
                    )
                    .await;
                }
            } else {
                booking_notice(
                    &booking,
                    &format!("payment-disputed-{payment_id}"),
                    notifications::BookingNoticeKind::PaymentDisputed,
                    "Your guide marked a reported external payment as declined or disputed. Review the remarks in My Bookings.",
                )
                .await;
            }
            enrich_booking_view(&db, &booking, "guide").await
        }
        Err(error) => {
            let _ = session.abort_transaction().await;
            Err(error)
        }
    }
}

pub(crate) async fn record_cancellation_in_tx(
    db: &Database,
    booking: &Document,
    actor_id: &str,
    role: &str,
    category: &str,
    reason: &str,
    session: &mut ClientSession,
) -> laravel::Result<()> {
    let booking_id = booking.get_str("_id").map_err(|_| invalid())?;
    let date = booking.get_str("date").unwrap_or("");
    let time = booking
        .get_str("time")
        .ok()
        .filter(|t| !t.is_empty())
        .unwrap_or("00:00");
    let cutoff_hours = i64::from(booking.get_i32("cancellation_cutoff_hours").unwrap_or(0));
    let within_free_window = start_utc(date, time)
        .ok()
        .is_some_and(|start| now().timestamp_millis() < start.timestamp_millis() - cutoff_hours * 3_600_000);
    let verified_paid = booking.get_i64("verified_paid_cents").unwrap_or(0);
    let resolution_required = role == "guide" || verified_paid > 0;
    let policy_version = booking
        .get_document("policy_snapshot")
        .ok()
        .and_then(|p| p.get_i32("version").ok())
        .unwrap_or(1);
    let policy_text = booking.get_str("cancellation_policy").unwrap_or("");
    let refund_policy = booking
        .get_document("policy_snapshot")
        .ok()
        .and_then(|p| p.get_str("refund_conditions").ok())
        .filter(|s| !s.is_empty())
        .unwrap_or(policy_text);

    let created = now();
    db.collection::<Document>("cancellation_records")
        .insert_one(doc! {
            "_id": new_id(),
            "booking_id": booking_id,
            "departure_id": booking.get("departure_id").cloned().unwrap_or(Bson::Null),
            "guide_id": booking.get_str("guide_id").unwrap_or(""),
            "tourist_id": booking.get_str("tourist_id").unwrap_or(""),
            "initiated_by_role": role,
            "actor_id": actor_id,
            "category": category,
            "reason": reason,
            "policy_version": policy_version,
            "applicable_policy": policy_text,
            "within_free_window": within_free_window,
            "resolution_required": resolution_required,
            "created_at": created,
        })
        .session(&mut *session)
        .await
        .map_err(database_error)?;

    let refund_status = if resolution_required {
        "resolution_required"
    } else {
        "not_applicable"
    };
    db.collection::<Document>("refund_resolutions")
        .update_one(
            doc! { "_id": booking_id },
            doc! {
                "$set": {
                    "booking_id": booking_id,
                    "guide_id": booking.get_str("guide_id").unwrap_or(""),
                    "tourist_id": booking.get_str("tourist_id").unwrap_or(""),
                    "status": refund_status,
                    "reason": reason,
                    "applicable_policy": refund_policy,
                    "updated_at": created,
                },
                "$setOnInsert": {
                    "reported_amount_cents": 0_i64,
                    "reported_date": "",
                    "notes": "",
                    "tourist_acknowledged": false,
                    "tourist_dispute_reason": "",
                    "created_at": created,
                }
            },
        )
        .upsert(true)
        .session(session)
        .await
        .map_err(database_error)?;
    Ok(())
}

pub async fn cancel_booking_detailed(
    booking_id: &str,
    actor_id: &str,
    role: &str,
    category: &str,
    reason: &str,
) -> laravel::Result<Value> {
    if !valid_object_id(booking_id) || !CANCELLATION_CATEGORIES.contains(&category) {
        return Err(invalid());
    }
    if role == "tourist" && category != "tourist_request" {
        return Err(invalid());
    }
    let clean_reason = clean_text(reason, 5, 500)?;
    let db = mongo::database().await?;
    let client = mongo::client().await?;
    let mut session = client.start_session().await.map_err(database_error)?;
    session.start_transaction().await.map_err(database_error)?;

    let result = async {
        let booking = db
            .collection::<Document>("tourist_bookings")
            .find_one(doc! { "_id": booking_id })
            .session(&mut session)
            .await
            .map_err(database_error)?
            .ok_or_else(|| laravel::abort(404))?;
        if role == "tourist" && booking.get_str("tourist_id").ok() != Some(actor_id)
            || role == "guide" && booking.get_str("guide_id").ok() != Some(actor_id)
        {
            return Err(laravel::abort(404));
        }
        let current = parse_status(booking.get_str("status").map_err(|_| invalid())?).ok_or_else(invalid)?;
        if !matches!(
            current,
            BookingStatus::Pending | BookingStatus::AcceptedAwaitingPayment | BookingStatus::Confirmed
        ) {
            return Err(conflict());
        }
        if booking.get_str("tour_type").ok() == Some("exclusive") {
            if current != BookingStatus::Pending {
                let guide_id = booking.get_str("guide_id").map_err(|_| invalid())?;
                let dates = booking_dates(&booking)?;
                release_day_locks(&db, guide_id, booking_id, &dates, &mut session).await?;
            }
        } else {
            adjust_departure(&db, &booking, current, BookingStatus::Cancelled, &mut session).await?;
        }
        record_cancellation_in_tx(&db, &booking, actor_id, role, category, &clean_reason, &mut session).await?;

        let updates = doc! {
            "status": "cancelled",
            "cancellation_category": category,
            "closed_reason": &clean_reason,
            "closed_at": now(),
            "expires_at": Bson::Null,
            "active_reservation": false,
            "updated_at": now(),
        };
        let updated = db
            .collection::<Document>("tourist_bookings")
            .update_one(
                doc! { "_id": booking_id, "status": status_name(current) },
                doc! { "$set": updates.clone() },
            )
            .session(&mut session)
            .await
            .map_err(database_error)?;
        if updated.matched_count != 1 {
            return Err(conflict());
        }
        db.collection::<Document>("booking_status_history")
            .insert_one(doc! {
                "booking_id": booking_id,
                "actor_id": actor_id,
                "from": status_name(current),
                "to": "cancelled",
                "category": category,
                "reason": &clean_reason,
                "created_at": now(),
            })
            .session(&mut session)
            .await
            .map_err(database_error)?;
        db.collection::<Document>("audit_logs")
            .insert_one(doc! {
                "actor_id": actor_id,
                "action": format!("booking_cancelled_{category}"),
                "resource": booking_id,
                "created_at": now(),
            })
            .session(&mut session)
            .await
            .map_err(database_error)?;
        let mut changed = booking;
        changed.extend(updates);
        Ok::<_, laravel::Error>(changed)
    }
    .await;

    match result {
        Ok(booking) => {
            commit(&mut session).await?;
            booking_notice(
                &booking,
                &format!("cancelled-{category}"),
                notifications::BookingNoticeKind::Cancelled,
                &format!("Booking cancelled ({}): {}", category.replace('_', " "), clean_reason),
            )
            .await;
            enrich_booking_view(&db, &booking, role).await
        }
        Err(error) => {
            let _ = session.abort_transaction().await;
            Err(error)
        }
    }
}

pub struct RefundResolutionDraft {
    pub status: String,
    pub reported_amount: String,
    pub reported_date: String,
    pub notes: String,
}

pub async fn update_refund_resolution(
    guide_id: &str,
    booking_id: &str,
    draft: RefundResolutionDraft,
) -> laravel::Result<Value> {
    if !valid_object_id(booking_id)
        || !matches!(
            draft.status.as_str(),
            "refund_pending" | "refund_reported_completed" | "rescheduling_agreed" | "not_applicable"
        )
    {
        return Err(invalid());
    }
    let amount = price_cents(&draft.reported_amount).ok_or_else(invalid)?;
    if !draft.reported_date.trim().is_empty() && local_dates(draft.reported_date.trim(), 1).is_err() {
        return Err(invalid());
    }
    let notes = clean_text(&draft.notes, 5, 1000)?;
    let db = mongo::database().await?;
    let booking = db
        .collection::<Document>("tourist_bookings")
        .find_one(doc! { "_id": booking_id, "guide_id": guide_id })
        .await
        .map_err(database_error)?
        .ok_or_else(|| laravel::abort(404))?;
    if booking.get_str("status").unwrap_or("") != "cancelled" {
        return Err(conflict());
    }
    if draft.status == "not_applicable"
        && (booking.get_i64("verified_paid_cents").unwrap_or(0) > 0
            || booking.get_str("cancellation_category").unwrap_or("") != "tourist_request")
    {
        return Err(conflict());
    }
    let refund_policy = booking
        .get_document("policy_snapshot")
        .ok()
        .and_then(|p| p.get_str("refund_conditions").ok())
        .unwrap_or_else(|| booking.get_str("cancellation_policy").unwrap_or(""));

    db.collection::<Document>("refund_resolutions")
        .update_one(
            doc! { "_id": booking_id },
            doc! {
                "$set": {
                    "booking_id": booking_id,
                    "guide_id": guide_id,
                    "tourist_id": booking.get_str("tourist_id").unwrap_or(""),
                    "status": &draft.status,
                    "applicable_policy": refund_policy,
                    "reported_amount_cents": amount,
                    "reported_date": draft.reported_date.trim(),
                    "notes": &notes,
                    "verification_disclaimer": "Guide-reported external refund status; not independently verified by ImpaExplore.",
                    "updated_at": now(),
                },
                "$setOnInsert": { "reason": booking.get_str("closed_reason").unwrap_or(""), "tourist_acknowledged": false, "tourist_dispute_reason": "", "created_at": now() }
            },
        )
        .upsert(true)
        .await
        .map_err(database_error)?;

    db.collection::<Document>("audit_logs")
        .insert_one(doc! {
            "actor_id": guide_id,
            "action": format!("refund_resolution_{}", draft.status),
            "resource": booking_id,
            "created_at": now(),
        })
        .await
        .map_err(database_error)?;

    booking_notice(
        &booking,
        &format!("refund-{}-{}", draft.status, now().timestamp_millis() / 1000),
        notifications::BookingNoticeKind::RefundUpdated,
        "Your guide updated the external refund or resolution status for this cancelled booking.",
    )
    .await;
    enrich_booking_view(&db, &booking, "guide").await
}

pub async fn respond_refund_resolution(
    tourist_id: &str,
    booking_id: &str,
    decision: &str,
    reason: &str,
) -> laravel::Result<Value> {
    if !valid_object_id(booking_id) || !matches!(decision, "acknowledge" | "dispute") {
        return Err(invalid());
    }
    let clean_reason = clean_text(reason, if decision == "dispute" { 5 } else { 0 }, 500)?;
    let db = mongo::database().await?;
    let booking = db
        .collection::<Document>("tourist_bookings")
        .find_one(doc! { "_id": booking_id, "tourist_id": tourist_id })
        .await
        .map_err(database_error)?
        .ok_or_else(|| laravel::abort(404))?;
    let update = if decision == "acknowledge" {
        doc! { "$set": { "tourist_acknowledged": true, "updated_at": now() } }
    } else {
        doc! { "$set": { "status": "refund_disputed", "tourist_acknowledged": false, "tourist_dispute_reason": &clean_reason, "updated_at": now() } }
    };
    let res = db
        .collection::<Document>("refund_resolutions")
        .update_one(doc! { "_id": booking_id }, update)
        .await
        .map_err(database_error)?;
    if res.matched_count != 1 {
        return Err(laravel::abort(404));
    }
    booking_notice(
        &booking,
        &format!("refund-tourist-{decision}-{}", now().timestamp_millis() / 1000),
        notifications::BookingNoticeKind::RefundUpdated,
        &format!("The tourist marked the external refund resolution as {decision}d."),
    )
    .await;
    enrich_booking_view(&db, &booking, "tourist").await
}

pub struct RescheduleProposalDraft {
    pub proposed_date: String,
    pub proposed_time: String,
    pub reason: String,
    pub meeting_point: String,
    pub transportation_note: String,
    pub itinerary_note: String,
}

pub async fn propose_reschedule(
    guide_id: &str,
    booking_id: &str,
    draft: RescheduleProposalDraft,
) -> laravel::Result<Value> {
    if !valid_object_id(booking_id) || draft.proposed_date <= philippine_today() {
        return Err(invalid());
    }
    start_utc(&draft.proposed_date, &draft.proposed_time)?;
    let reason = clean_text(&draft.reason, 5, 500)?;
    let meeting = clean_text(&draft.meeting_point, 0, 200)?;
    let transport_note = clean_text(&draft.transportation_note, 0, 500)?;
    let itinerary_note = clean_text(&draft.itinerary_note, 0, 500)?;

    let db = mongo::database().await?;
    let booking = db
        .collection::<Document>("tourist_bookings")
        .find_one(doc! { "_id": booking_id, "guide_id": guide_id })
        .await
        .map_err(database_error)?
        .ok_or_else(|| laravel::abort(404))?;
    if booking.get_str("tour_type").ok() != Some("exclusive")
        || !matches!(
            booking.get_str("status").unwrap_or(""),
            "confirmed" | "accepted_awaiting_payment"
        )
    {
        return Err(conflict());
    }
    let duration = booking_dates(&booking)?.len() as u8;
    let proposed_dates = local_dates(&draft.proposed_date, duration).map_err(|_| invalid())?;
    for day in &proposed_dates {
        if let Some(lock) = db
            .collection::<Document>("guide_availability")
            .find_one(doc! { "_id": format!("{guide_id}:{day}") })
            .await
            .map_err(database_error)?
        {
            if lock.get_str("tour_id").ok() != Some(booking_id) {
                return Err(conflict());
            }
        }
    }

    db.collection::<Document>("rescheduling_proposals")
        .update_many(
            doc! { "booking_id": booking_id, "status": "pending_tourist" },
            doc! { "$set": { "status": "superseded", "updated_at": now() } },
        )
        .await
        .map_err(database_error)?;

    let proposal_id = new_id();
    db.collection::<Document>("rescheduling_proposals")
        .insert_one(doc! {
            "_id": &proposal_id,
            "booking_id": booking_id,
            "guide_id": guide_id,
            "tourist_id": booking.get_str("tourist_id").unwrap_or(""),
            "original_date": booking.get_str("date").unwrap_or(""),
            "original_time": booking.get_str("time").unwrap_or(""),
            "proposed_date": &draft.proposed_date,
            "proposed_time": &draft.proposed_time,
            "proposed_dates": &proposed_dates,
            "reason": &reason,
            "meeting_point": &meeting,
            "transportation_note": &transport_note,
            "itinerary_note": &itinerary_note,
            "status": "pending_tourist",
            "created_at": now(),
            "updated_at": now(),
        })
        .await
        .map_err(database_error)?;

    booking_notice(
        &booking,
        &format!("reschedule-proposed-{proposal_id}"),
        notifications::BookingNoticeKind::Rescheduled,
        &format!(
            "Your guide proposed rescheduling this tour to {} at {}. Your approval is required before the date changes.",
            draft.proposed_date, draft.proposed_time
        ),
    )
    .await;
    enrich_booking_view(&db, &booking, "guide").await
}

pub async fn respond_reschedule(
    tourist_id: &str,
    booking_id: &str,
    decision: &str,
    notes: &str,
) -> laravel::Result<Value> {
    if !valid_object_id(booking_id) || !matches!(decision, "accept" | "reject") {
        return Err(invalid());
    }
    let clean_notes = clean_text(notes, 0, 500)?;
    let db = mongo::database().await?;
    let client = mongo::client().await?;
    let mut session = client.start_session().await.map_err(database_error)?;
    session.start_transaction().await.map_err(database_error)?;

    let result = async {
        let booking = db
            .collection::<Document>("tourist_bookings")
            .find_one(doc! { "_id": booking_id, "tourist_id": tourist_id })
            .session(&mut session)
            .await
            .map_err(database_error)?
            .ok_or_else(|| laravel::abort(404))?;
        let proposal = db
            .collection::<Document>("rescheduling_proposals")
            .find_one(doc! { "booking_id": booking_id, "status": "pending_tourist" })
            .session(&mut session)
            .await
            .map_err(database_error)?
            .ok_or_else(|| laravel::abort(404))?;
        let proposal_id = proposal.get_str("_id").map_err(|_| invalid())?.to_owned();
        let guide_id = booking.get_str("guide_id").map_err(|_| invalid())?;

        if decision == "accept" {
            approved_guide(&db, guide_id, &mut session).await?;
            let new_date = proposal.get_str("proposed_date").map_err(|_| invalid())?;
            let new_time = proposal.get_str("proposed_time").map_err(|_| invalid())?;
            if new_date <= philippine_today().as_str() {
                return Err(conflict());
            }
            let new_start = start_utc(new_date, new_time)?;
            let old_dates = booking_dates(&booking)?;
            let next_dates: Vec<String> = proposal
                .get_array("proposed_dates")
                .map_err(|_| invalid())?
                .iter()
                .filter_map(|v| v.as_str().map(str::to_owned))
                .collect();
            release_day_locks(&db, guide_id, booking_id, &old_dates, &mut session).await?;
            claim_days(&db, guide_id, booking_id, "exclusive", &next_dates, &mut session).await?;

            let mut updates = doc! {
                "date": new_date,
                "time": new_time,
                "dates": &next_dates,
                "updated_at": now(),
            };
            if booking.get_str("original_date").is_err() {
                updates.insert("original_date", booking.get_str("date").unwrap_or(""));
                updates.insert("original_time", booking.get_str("time").unwrap_or(""));
            }
            if booking.get_datetime("expires_at").is_ok_and(|exp| exp > &new_start) {
                let deadline = capped_deadline(now(), hours("BOOKING_PAYMENT_HOURS", 48), new_start);
                updates.insert("expires_at", deadline);
            }
            db.collection::<Document>("tourist_bookings")
                .update_one(doc! { "_id": booking_id }, doc! { "$set": updates.clone() })
                .session(&mut session)
                .await
                .map_err(database_error)?;
            db.collection::<Document>("rescheduling_proposals")
                .update_one(
                    doc! { "_id": &proposal_id, "status": "pending_tourist" },
                    doc! { "$set": { "status": "accepted", "tourist_notes": &clean_notes, "responded_at": now(), "updated_at": now() } },
                )
                .session(&mut session)
                .await
                .map_err(database_error)?;
            db.collection::<Document>("audit_logs")
                .insert_one(doc! { "actor_id": tourist_id, "action": "reschedule_accepted", "resource": booking_id, "created_at": now() })
                .session(&mut session)
                .await
                .map_err(database_error)?;
            let mut updated_booking = booking;
            updated_booking.extend(updates);
            Ok::<_, laravel::Error>((updated_booking, proposal_id))
        } else {
            db.collection::<Document>("rescheduling_proposals")
                .update_one(
                    doc! { "_id": &proposal_id, "status": "pending_tourist" },
                    doc! { "$set": { "status": "rejected", "tourist_notes": &clean_notes, "responded_at": now(), "updated_at": now() } },
                )
                .session(&mut session)
                .await
                .map_err(database_error)?;
            db.collection::<Document>("audit_logs")
                .insert_one(doc! { "actor_id": tourist_id, "action": "reschedule_rejected", "resource": booking_id, "created_at": now() })
                .session(&mut session)
                .await
                .map_err(database_error)?;
            Ok::<_, laravel::Error>((booking, proposal_id))
        }
    }
    .await;

    match result {
        Ok((booking, proposal_id)) => {
            commit(&mut session).await?;
            booking_notice(
                &booking,
                &format!("reschedule-{decision}-{proposal_id}"),
                notifications::BookingNoticeKind::Rescheduled,
                &format!("The tourist {decision}ed the proposed tour rescheduling."),
            )
            .await;
            enrich_booking_view(&db, &booking, "tourist").await
        }
        Err(error) => {
            let _ = session.abort_transaction().await;
            Err(error)
        }
    }
}

pub struct TransferRequestDraft {
    pub replacement_name: String,
    pub replacement_email: String,
    pub replacement_phone: String,
    pub notes: String,
}

pub async fn request_transfer(
    tourist_id: &str,
    booking_id: &str,
    draft: TransferRequestDraft,
) -> laravel::Result<Value> {
    if !valid_object_id(booking_id) || !form_rules::valid_name(&draft.replacement_name) {
        return Err(invalid());
    }
    let email = clean_text(&draft.replacement_email, 5, 160)?.to_ascii_lowercase();
    if !email.contains('@') {
        return Err(invalid());
    }
    let phone = form_rules::normalize_ph_mobile(&draft.replacement_phone).ok_or_else(invalid)?;
    let notes = clean_text(&draft.notes, 0, 500)?;

    let db = mongo::database().await?;
    let booking = db
        .collection::<Document>("tourist_bookings")
        .find_one(doc! { "_id": booking_id, "tourist_id": tourist_id })
        .await
        .map_err(database_error)?
        .ok_or_else(|| laravel::abort(404))?;
    if !matches!(
        booking.get_str("status").unwrap_or(""),
        "accepted_awaiting_payment" | "confirmed"
    ) {
        return Err(conflict());
    }
    let allowed = booking
        .get_document("policy_snapshot")
        .ok()
        .and_then(|p| p.get_bool("participant_transfer_allowed").ok())
        .unwrap_or(false);
    if !allowed {
        return Err(conflict());
    }
    if db
        .collection::<Document>("participant_transfers")
        .find_one(doc! { "booking_id": booking_id, "status": "pending_guide" })
        .await
        .map_err(database_error)?
        .is_some()
    {
        return Err(conflict());
    }

    let id = new_id();
    db.collection::<Document>("participant_transfers")
        .insert_one(doc! {
            "_id": &id,
            "booking_id": booking_id,
            "guide_id": booking.get_str("guide_id").unwrap_or(""),
            "tourist_id": tourist_id,
            "replacement_name": draft.replacement_name.trim(),
            "replacement_email": &email,
            "replacement_phone": &phone,
            "notes": &notes,
            "status": "pending_guide",
            "created_at": now(),
            "updated_at": now(),
        })
        .await
        .map_err(database_error)?;

    booking_notice(
        &booking,
        &format!("transfer-requested-{id}"),
        notifications::BookingNoticeKind::TransferUpdated,
        "A participant transfer was requested for this booking and awaits guide review.",
    )
    .await;
    enrich_booking_view(&db, &booking, "tourist").await
}

pub async fn decide_transfer(guide_id: &str, booking_id: &str, decision: &str, reason: &str) -> laravel::Result<Value> {
    if !valid_object_id(booking_id) || !matches!(decision, "approve" | "reject") {
        return Err(invalid());
    }
    let clean_reason = clean_text(reason, if decision == "reject" { 5 } else { 0 }, 500)?;
    let db = mongo::database().await?;
    let client = mongo::client().await?;
    let mut session = client.start_session().await.map_err(database_error)?;
    session.start_transaction().await.map_err(database_error)?;

    let result = async {
        let booking = db
            .collection::<Document>("tourist_bookings")
            .find_one(doc! { "_id": booking_id, "guide_id": guide_id })
            .session(&mut session)
            .await
            .map_err(database_error)?
            .ok_or_else(|| laravel::abort(404))?;
        let transfer = db
            .collection::<Document>("participant_transfers")
            .find_one(doc! { "booking_id": booking_id, "status": "pending_guide" })
            .session(&mut session)
            .await
            .map_err(database_error)?
            .ok_or_else(|| laravel::abort(404))?;
        let transfer_id = transfer.get_str("_id").map_err(|_| invalid())?.to_owned();
        let next_status = if decision == "approve" { "approved" } else { "rejected" };
        db.collection::<Document>("participant_transfers")
            .update_one(
                doc! { "_id": &transfer_id, "status": "pending_guide" },
                doc! { "$set": { "status": next_status, "decision_reason": &clean_reason, "decided_at": now(), "updated_at": now() } },
            )
            .session(&mut session)
            .await
            .map_err(database_error)?;

        let mut updated_booking = booking;
        if decision == "approve" {
            let info = doc! {
                "primary_name": transfer.get_str("replacement_name").unwrap_or(""),
                "primary_email": transfer.get_str("replacement_email").unwrap_or(""),
                "primary_phone": transfer.get_str("replacement_phone").unwrap_or(""),
                "transferred": true,
                "transferred_at": now(),
            };
            db.collection::<Document>("tourist_bookings")
                .update_one(
                    doc! { "_id": booking_id },
                    doc! { "$set": { "participant_info": info.clone(), "updated_at": now() } },
                )
                .session(&mut session)
                .await
                .map_err(database_error)?;
            updated_booking.insert("participant_info", info);
        }
        db.collection::<Document>("audit_logs")
            .insert_one(doc! { "actor_id": guide_id, "action": format!("participant_transfer_{next_status}"), "resource": booking_id, "created_at": now() })
            .session(&mut session)
            .await
            .map_err(database_error)?;
        Ok::<_, laravel::Error>((updated_booking, transfer_id, next_status))
    }
    .await;

    match result {
        Ok((booking, transfer_id, next_status)) => {
            commit(&mut session).await?;
            booking_notice(
                &booking,
                &format!("transfer-{next_status}-{transfer_id}"),
                notifications::BookingNoticeKind::TransferUpdated,
                &format!("Your guide {next_status} the participant transfer request."),
            )
            .await;
            enrich_booking_view(&db, &booking, "guide").await
        }
        Err(error) => {
            let _ = session.abort_transaction().await;
            Err(error)
        }
    }
}

pub async fn report_no_show(
    guide_id: &str,
    booking_id: &str,
    no_show_date: &str,
    participant_summary: &str,
    reason: &str,
) -> laravel::Result<Value> {
    if !valid_object_id(booking_id)
        || local_dates(no_show_date, 1).is_err()
        || no_show_date > philippine_today().as_str()
    {
        return Err(invalid());
    }
    let summary = clean_text(participant_summary, 2, 200)?;
    let clean_reason = clean_text(reason, 5, 500)?;

    let db = mongo::database().await?;
    let booking = db
        .collection::<Document>("tourist_bookings")
        .find_one(doc! { "_id": booking_id, "guide_id": guide_id })
        .await
        .map_err(database_error)?
        .ok_or_else(|| laravel::abort(404))?;
    if booking.get_str("status").unwrap_or("") != "confirmed" {
        return Err(conflict());
    }
    let policy = booking
        .get_document("policy_snapshot")
        .ok()
        .and_then(|p| p.get_str("no_show_policy").ok())
        .unwrap_or("No-show recorded under accepted booking terms.");

    db.collection::<Document>("no_show_records")
        .update_one(
            doc! { "_id": booking_id },
            doc! {
                "$set": {
                    "booking_id": booking_id,
                    "guide_id": guide_id,
                    "tourist_id": booking.get_str("tourist_id").unwrap_or(""),
                    "no_show_date": no_show_date,
                    "participant_summary": &summary,
                    "reason": &clean_reason,
                    "applicable_policy": policy,
                    "status": "reported_by_guide",
                    "verification_disclaimer": "Guide-reported attendance record; not independently verified by ImpaExplore.",
                    "updated_at": now(),
                },
                "$setOnInsert": { "tourist_dispute_reason": "", "created_at": now() }
            },
        )
        .upsert(true)
        .await
        .map_err(database_error)?;
    db.collection::<Document>("audit_logs")
        .insert_one(doc! { "actor_id": guide_id, "action": "guide_reported_no_show", "resource": booking_id, "created_at": now() })
        .await
        .map_err(database_error)?;

    booking_notice(
        &booking,
        &format!("no-show-reported-{}", now().timestamp_millis() / 1000),
        notifications::BookingNoticeKind::NoShowUpdated,
        "The guide recorded a no-show report on this booking. You may review or dispute this report in My Bookings.",
    )
    .await;
    enrich_booking_view(&db, &booking, "guide").await
}

pub async fn dispute_no_show(tourist_id: &str, booking_id: &str, reason: &str) -> laravel::Result<Value> {
    if !valid_object_id(booking_id) {
        return Err(invalid());
    }
    let clean_reason = clean_text(reason, 5, 500)?;
    let db = mongo::database().await?;
    let booking = db
        .collection::<Document>("tourist_bookings")
        .find_one(doc! { "_id": booking_id, "tourist_id": tourist_id })
        .await
        .map_err(database_error)?
        .ok_or_else(|| laravel::abort(404))?;
    let res = db
        .collection::<Document>("no_show_records")
        .update_one(
            doc! { "_id": booking_id },
            doc! { "$set": { "status": "disputed_by_tourist", "tourist_dispute_reason": &clean_reason, "disputed_at": now(), "updated_at": now() } },
        )
        .await
        .map_err(database_error)?;
    if res.matched_count != 1 {
        return Err(laravel::abort(404));
    }
    booking_notice(
        &booking,
        &format!("no-show-disputed-{}", now().timestamp_millis() / 1000),
        notifications::BookingNoticeKind::NoShowUpdated,
        "The tourist disputed the guide-reported no-show record.",
    )
    .await;
    enrich_booking_view(&db, &booking, "tourist").await
}

pub async fn send_due_payment_reminders(limit: usize) -> laravel::Result<usize> {
    let db = mongo::database().await?;
    let soon = mongodb::bson::DateTime::from_millis(now().timestamp_millis() + 6 * 3_600_000);
    let mut cursor = db
        .collection::<Document>("tourist_bookings")
        .find(doc! {
            "status": "accepted_awaiting_payment",
            "expires_at": { "$gt": now(), "$lte": soon },
            "payment_reminder_sent": { "$ne": true },
        })
        .limit(limit.min(50) as i64)
        .await
        .map_err(database_error)?;
    let mut sent = 0;
    while cursor.advance().await.map_err(database_error)? {
        let booking = cursor.deserialize_current().map_err(database_error)?;
        if let Ok(id) = booking.get_str("_id") {
            let updated = db
                .collection::<Document>("tourist_bookings")
                .update_one(
                    doc! { "_id": id, "payment_reminder_sent": { "$ne": true } },
                    doc! { "$set": { "payment_reminder_sent": true } },
                )
                .await
                .map_err(database_error)?;
            if updated.matched_count == 1 {
                booking_notice(
                    &booking,
                    "payment-reminder",
                    notifications::BookingNoticeKind::PaymentReminder,
                    "Reminder: your booking payment deadline is approaching. Settle and report your reservation fee directly with your guide before the deadline.",
                )
                .await;
                sent += 1;
            }
        }
    }
    Ok(sent)
}
