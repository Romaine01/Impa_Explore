use mongodb::bson::{Document, doc};
use mongodb::{Database, IndexModel};
use serde_json::{Value, json};

use crate::services::bookings::{booking_notice, database_error, invalid, new_id, now, philippine_today};
use crate::services::{mongo, notifications};

pub const RESTRICTION_SEVERITIES: [&str; 3] = ["advisory", "restriction", "closure"];
pub const OPERATIONAL_ISSUE_TYPES: [&str; 5] = [
    "trail_hazard",
    "weather_disruption",
    "transport_breakdown",
    "access_restriction",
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

async fn ensure_safety_indexes(db: &Database) -> laravel::Result<()> {
    db.collection::<Document>("destination_restrictions")
        .create_index(
            IndexModel::builder()
                .keys(doc! { "destination_slug": 1, "active": 1, "created_at": -1 })
                .build(),
        )
        .await
        .map_err(database_error)?;
    db.collection::<Document>("operational_reports")
        .create_index(
            IndexModel::builder()
                .keys(doc! { "guide_id": 1, "created_at": -1 })
                .build(),
        )
        .await
        .map_err(database_error)?;
    Ok(())
}

fn restriction_view(doc: &Document) -> Value {
    json!({
        "id": doc.get_str("_id").unwrap_or(""),
        "destination_slug": doc.get_str("destination_slug").unwrap_or(""),
        "severity": doc.get_str("severity").unwrap_or("advisory"),
        "title": doc.get_str("title").unwrap_or(""),
        "details": doc.get_str("details").unwrap_or(""),
        "access_requirements": doc.get_str("access_requirements").unwrap_or(""),
        "emergency_contact": doc.get_str("emergency_contact").unwrap_or(""),
        "active": doc.get_bool("active").unwrap_or(false),
        "created_at": doc.get_datetime("created_at").ok().map(|d| d.to_string()),
        "updated_at": doc.get_datetime("updated_at").ok().map(|d| d.to_string()),
    })
}

pub async fn public_advisories_for_destination(slug: &str) -> laravel::Result<Vec<Value>> {
    let mut cursor = mongo::database()
        .await?
        .collection::<Document>("destination_restrictions")
        .find(doc! { "destination_slug": slug, "active": true })
        .sort(doc! { "created_at": -1 })
        .limit(20)
        .await
        .map_err(database_error)?;
    let mut items = Vec::new();
    while cursor.advance().await.map_err(database_error)? {
        items.push(restriction_view(&cursor.deserialize_current().map_err(database_error)?));
    }
    Ok(items)
}

pub async fn list_admin_restrictions() -> laravel::Result<Vec<Value>> {
    let mut cursor = mongo::database()
        .await?
        .collection::<Document>("destination_restrictions")
        .find(doc! {})
        .sort(doc! { "created_at": -1 })
        .limit(100)
        .await
        .map_err(database_error)?;
    let mut items = Vec::new();
    while cursor.advance().await.map_err(database_error)? {
        items.push(restriction_view(&cursor.deserialize_current().map_err(database_error)?));
    }
    Ok(items)
}

pub struct RestrictionDraft {
    pub destination_slug: String,
    pub severity: String,
    pub title: String,
    pub details: String,
    pub access_requirements: String,
    pub emergency_contact: String,
    pub active: bool,
}

pub async fn publish_destination_restriction(admin_id: &str, draft: RestrictionDraft) -> laravel::Result<Value> {
    if !RESTRICTION_SEVERITIES.contains(&draft.severity.as_str())
        || draft.destination_slug.len() > 120
        || !draft
            .destination_slug
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    {
        return Err(invalid());
    }
    let title = clean_text(&draft.title, 5, 160)?;
    let details = clean_text(&draft.details, 10, 1500)?;
    let access_req = clean_text(&draft.access_requirements, 0, 500)?;
    let emergency = clean_text(&draft.emergency_contact, 0, 300)?;

    let db = mongo::database().await?;
    ensure_safety_indexes(&db).await?;

    let destination = db
        .collection::<Document>("destinations")
        .find_one(doc! { "slug": &draft.destination_slug, "archived": { "$ne": true } })
        .await
        .map_err(database_error)?
        .ok_or_else(|| laravel::abort(404))?;
    let destination_title = destination.get_str("title").unwrap_or(&draft.destination_slug);

    let id = new_id();
    let created = now();
    let doc = doc! {
        "_id": &id,
        "destination_slug": &draft.destination_slug,
        "severity": &draft.severity,
        "title": &title,
        "details": &details,
        "access_requirements": &access_req,
        "emergency_contact": &emergency,
        "active": draft.active,
        "created_by": admin_id,
        "created_at": created,
        "updated_at": created,
    };

    db.collection::<Document>("destination_restrictions")
        .insert_one(doc.clone())
        .await
        .map_err(database_error)?;

    if draft.severity == "closure" && draft.active {
        db.collection::<Document>("destinations")
            .update_one(
                doc! { "slug": &draft.destination_slug },
                doc! { "$set": { "closed": true, "updated_at": laravel::now().to_string() } },
            )
            .await
            .map_err(database_error)?;
    }

    db.collection::<Document>("audit_logs")
        .insert_one(doc! {
            "actor_id": admin_id,
            "action": format!("destination_restriction_{}", draft.severity),
            "resource": &id,
            "destination_slug": &draft.destination_slug,
            "created_at": created,
        })
        .await
        .map_err(database_error)?;

    if draft.active && matches!(draft.severity.as_str(), "restriction" | "closure") {
        let mut cursor = db
            .collection::<Document>("tourist_bookings")
            .find(doc! {
                "destination_slug": &draft.destination_slug,
                "status": { "$in": ["pending", "accepted_awaiting_payment", "confirmed"] },
                "date": { "$gte": philippine_today() },
            })
            .limit(200)
            .await
            .map_err(database_error)?;
        let msg = format!(
            "Safety {} posted for {}: {} — {}. Review your booking and coordinate directly with your guide.",
            draft.severity, destination_title, title, details
        );
        while cursor.advance().await.map_err(database_error)? {
            let booking = cursor.deserialize_current().map_err(database_error)?;
            booking_notice(
                &booking,
                &format!("safety-{id}"),
                notifications::BookingNoticeKind::SafetyAlert,
                &msg,
            )
            .await;
        }
    }

    Ok(restriction_view(&doc))
}

pub async fn set_restriction_active(admin_id: &str, id: &str, active: bool) -> laravel::Result<Value> {
    if id.len() != 24 || !id.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(invalid());
    }
    let db = mongo::database().await?;
    let existing = db
        .collection::<Document>("destination_restrictions")
        .find_one(doc! { "_id": id })
        .await
        .map_err(database_error)?
        .ok_or_else(|| laravel::abort(404))?;
    let slug = existing.get_str("destination_slug").unwrap_or("").to_owned();

    db.collection::<Document>("destination_restrictions")
        .update_one(
            doc! { "_id": id },
            doc! { "$set": { "active": active, "updated_at": now() } },
        )
        .await
        .map_err(database_error)?;

    if existing.get_str("severity").unwrap_or("") == "closure" {
        let any_active_closure = db
            .collection::<Document>("destination_restrictions")
            .count_documents(doc! { "destination_slug": &slug, "severity": "closure", "active": true })
            .await
            .map_err(database_error)?
            > 0;
        db.collection::<Document>("destinations")
            .update_one(
                doc! { "slug": &slug },
                doc! { "$set": { "closed": any_active_closure, "updated_at": laravel::now().to_string() } },
            )
            .await
            .map_err(database_error)?;
    }

    db.collection::<Document>("audit_logs")
        .insert_one(doc! {
            "actor_id": admin_id,
            "action": if active { "destination_restriction_activated" } else { "destination_restriction_deactivated" },
            "resource": id,
            "created_at": now(),
        })
        .await
        .map_err(database_error)?;

    let mut updated = existing;
    updated.insert("active", active);
    Ok(restriction_view(&updated))
}

pub struct OperationalIssueDraft {
    pub target_kind: String,
    pub target_id: String,
    pub issue_type: String,
    pub summary: String,
    pub details: String,
    pub notify_tourists: bool,
}

pub async fn report_operational_issue(guide_id: &str, draft: OperationalIssueDraft) -> laravel::Result<Value> {
    if !matches!(draft.target_kind.as_str(), "booking" | "departure")
        || draft.target_id.len() != 24
        || !draft.target_id.bytes().all(|b| b.is_ascii_hexdigit())
        || !OPERATIONAL_ISSUE_TYPES.contains(&draft.issue_type.as_str())
    {
        return Err(invalid());
    }
    let summary = clean_text(&draft.summary, 5, 200)?;
    let details = clean_text(&draft.details, 10, 1500)?;

    let db = mongo::database().await?;
    ensure_safety_indexes(&db).await?;

    let mut affected_bookings = Vec::new();
    if draft.target_kind == "booking" {
        let booking = db
            .collection::<Document>("tourist_bookings")
            .find_one(doc! { "_id": &draft.target_id, "guide_id": guide_id })
            .await
            .map_err(database_error)?
            .ok_or_else(|| laravel::abort(404))?;
        affected_bookings.push(booking);
    } else {
        let _departure = db
            .collection::<Document>("tour_departures")
            .find_one(doc! { "_id": &draft.target_id, "guide_id": guide_id })
            .await
            .map_err(database_error)?
            .ok_or_else(|| laravel::abort(404))?;
        let mut cursor = db
            .collection::<Document>("tourist_bookings")
            .find(doc! {
                "departure_id": &draft.target_id,
                "status": { "$in": ["pending", "accepted_awaiting_payment", "confirmed"] },
            })
            .await
            .map_err(database_error)?;
        while cursor.advance().await.map_err(database_error)? {
            affected_bookings.push(cursor.deserialize_current().map_err(database_error)?);
        }
    }

    let id = new_id();
    let created = now();
    let record = doc! {
        "_id": &id,
        "guide_id": guide_id,
        "target_kind": &draft.target_kind,
        "target_id": &draft.target_id,
        "issue_type": &draft.issue_type,
        "summary": &summary,
        "details": &details,
        "notified_count": if draft.notify_tourists { affected_bookings.len() as i32 } else { 0 },
        "created_at": created,
    };

    db.collection::<Document>("operational_reports")
        .insert_one(record)
        .await
        .map_err(database_error)?;
    db.collection::<Document>("audit_logs")
        .insert_one(doc! {
            "actor_id": guide_id,
            "action": format!("guide_operational_issue_{}", draft.issue_type),
            "resource": &id,
            "target_id": &draft.target_id,
            "created_at": created,
        })
        .await
        .map_err(database_error)?;

    if draft.notify_tourists {
        let msg = format!(
            "Operational update from your guide ({}): {} — {}",
            draft.issue_type.replace('_', " "),
            summary,
            details
        );
        for booking in &affected_bookings {
            booking_notice(
                booking,
                &format!("ops-{id}"),
                notifications::BookingNoticeKind::SafetyAlert,
                &msg,
            )
            .await;
        }
    }

    Ok(json!({
        "id": id,
        "target_kind": draft.target_kind,
        "target_id": draft.target_id,
        "issue_type": draft.issue_type,
        "summary": summary,
        "notified_count": if draft.notify_tourists { affected_bookings.len() } else { 0 },
    }))
}

pub async fn list_guide_operational_issues(guide_id: &str) -> laravel::Result<Vec<Value>> {
    let mut cursor = mongo::database()
        .await?
        .collection::<Document>("operational_reports")
        .find(doc! { "guide_id": guide_id })
        .sort(doc! { "created_at": -1 })
        .limit(50)
        .await
        .map_err(database_error)?;
    let mut items = Vec::new();
    while cursor.advance().await.map_err(database_error)? {
        let item = cursor.deserialize_current().map_err(database_error)?;
        items.push(json!({
            "id": item.get_str("_id").unwrap_or(""),
            "target_kind": item.get_str("target_kind").unwrap_or(""),
            "target_id": item.get_str("target_id").unwrap_or(""),
            "issue_type": item.get_str("issue_type").unwrap_or(""),
            "summary": item.get_str("summary").unwrap_or(""),
            "details": item.get_str("details").unwrap_or(""),
            "notified_count": item.get_i32("notified_count").unwrap_or(0),
            "created_at": item.get_datetime("created_at").ok().map(|d| d.to_string()),
        }));
    }
    Ok(items)
}
