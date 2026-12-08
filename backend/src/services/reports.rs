use mongodb::bson::{Bson, Document, doc};
use mongodb::options::IndexOptions;
use mongodb::{Database, IndexModel};
use serde_json::{Value, json};

use crate::services::bookings::{conflict, database_error, invalid, new_id, now};
use crate::services::mongo;

pub const REPORT_CATEGORIES: [&str; 12] = [
    "unverified_payment",
    "incorrect_payment_instructions",
    "disputed_cancellation_charge",
    "unresolved_refund",
    "guide_no_show",
    "misleading_booking_info",
    "misleading_guide_info",
    "inappropriate_review",
    "inappropriate_photograph",
    "unsafe_tour_experience",
    "external_payment_dispute",
    "cancellation_or_refund_complaint",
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

async fn ensure_report_indexes(db: &Database) -> laravel::Result<()> {
    db.collection::<Document>("booking_reports")
        .create_index(
            IndexModel::builder()
                .keys(doc! { "tourist_id": 1, "target_key": 1, "category": 1, "active_open": 1 })
                .options(
                    IndexOptions::builder()
                        .unique(true)
                        .partial_filter_expression(doc! { "active_open": true })
                        .build(),
                )
                .build(),
        )
        .await
        .map_err(database_error)?;
    Ok(())
}

fn report_view(doc: &Document) -> Value {
    let history: Vec<Value> = doc
        .get_array("resolution_history")
        .ok()
        .map(|arr| {
            arr.iter()
                .filter_map(Bson::as_document)
                .map(|entry| {
                    json!({
                        "status": entry.get_str("status").unwrap_or(""),
                        "moderation_action": entry.get_str("moderation_action").unwrap_or(""),
                        "notes": entry.get_str("notes").unwrap_or(""),
                        "created_at": entry.get_datetime("created_at").ok().map(|d| d.to_string()),
                    })
                })
                .collect()
        })
        .unwrap_or_default();

    json!({
        "id": doc.get_str("_id").unwrap_or(""),
        "booking_id": doc.get_str("booking_id").unwrap_or(""),
        "target_type": doc.get_str("target_type").unwrap_or("booking"),
        "target_id": doc.get_str("target_id").unwrap_or_else(|_| doc.get_str("booking_id").unwrap_or("")),
        "tourist_name": doc.get_str("tourist_name").unwrap_or(""),
        "guide_name": doc.get_str("guide_name").unwrap_or(""),
        "guide_slug": doc.get_str("guide_slug").unwrap_or(""),
        "experience_title": doc.get_str("experience_title").unwrap_or(""),
        "category": doc.get_str("category").unwrap_or(""),
        "summary": doc.get_str("summary").unwrap_or(""),
        "evidence_notes": doc.get_str("evidence_notes").unwrap_or(""),
        "evidence_snapshot": doc.get_document("evidence_snapshot").ok(),
        "status": doc.get_str("status").unwrap_or("open"),
        "moderation_action": doc.get_str("moderation_action").unwrap_or(""),
        "admin_notes": doc.get_str("admin_notes").unwrap_or(""),
        "resolution_history": history,
        "created_at": doc.get_datetime("created_at").ok().map(|d| d.to_string()),
        "updated_at": doc.get_datetime("updated_at").ok().map(|d| d.to_string()),
    })
}

pub async fn submit_booking_report(
    tourist_id: &str,
    tourist_name: &str,
    booking_id: &str,
    category: &str,
    summary: &str,
    evidence_notes: &str,
) -> laravel::Result<Value> {
    if booking_id.len() != 24
        || !booking_id.bytes().all(|b| b.is_ascii_hexdigit())
        || !REPORT_CATEGORIES.contains(&category)
    {
        return Err(invalid());
    }
    let clean_summary = clean_text(summary, 10, 300)?;
    let clean_evidence = clean_text(evidence_notes, 10, 2000)?;

    let db = mongo::database().await?;
    ensure_report_indexes(&db).await?;
    let booking = db
        .collection::<Document>("tourist_bookings")
        .find_one(doc! { "_id": booking_id, "tourist_id": tourist_id })
        .await
        .map_err(database_error)?
        .ok_or_else(|| laravel::abort(404))?;

    let target_key = format!("booking:{booking_id}");
    if db
        .collection::<Document>("booking_reports")
        .find_one(
            doc! { "tourist_id": tourist_id, "target_key": &target_key, "category": category, "active_open": true },
        )
        .await
        .map_err(database_error)?
        .is_some()
    {
        return Err(conflict());
    }

    let id = new_id();
    let created = now();
    let snapshot = doc! {
        "tour_date": booking.get_str("date").unwrap_or(""),
        "booking_status": booking.get_str("status").unwrap_or(""),
        "external_payment_status": booking.get_str("external_payment_status").unwrap_or("unpaid"),
        "total_price_cents": booking.get_i64("total_price_cents").unwrap_or_else(|_| booking.get_i64("price_cents").unwrap_or(0)),
        "verified_paid_cents": booking.get_i64("verified_paid_cents").unwrap_or(0),
    };
    let doc = doc! {
        "_id": &id,
        "booking_id": booking_id,
        "target_type": "booking",
        "target_id": booking_id,
        "target_key": &target_key,
        "tourist_id": tourist_id,
        "tourist_name": tourist_name,
        "guide_id": booking.get_str("guide_id").unwrap_or(""),
        "guide_name": booking.get_str("guide_name").unwrap_or(""),
        "guide_slug": booking.get_str("guide_slug").unwrap_or(""),
        "experience_title": booking.get_str("experience_title").unwrap_or(""),
        "category": category,
        "summary": &clean_summary,
        "evidence_notes": &clean_evidence,
        "evidence_snapshot": snapshot,
        "status": "open",
        "active_open": true,
        "moderation_action": "",
        "admin_notes": "",
        "resolution_history": Bson::Array(vec![]),
        "created_at": created,
        "updated_at": created,
    };
    db.collection::<Document>("booking_reports")
        .insert_one(doc.clone())
        .await
        .map_err(database_error)?;
    db.collection::<Document>("audit_logs")
        .insert_one(doc! {
            "actor_id": tourist_id,
            "action": format!("booking_report_submitted_{category}"),
            "resource": &id,
            "created_at": created,
        })
        .await
        .map_err(database_error)?;
    Ok(report_view(&doc))
}

#[allow(clippy::too_many_arguments)]
pub async fn submit_content_report(
    reporter_id: &str,
    reporter_name: &str,
    category: &str,
    target_type: &str,
    target_id: &str,
    guide_id: &str,
    guide_name: &str,
    guide_slug: &str,
    experience_title: &str,
    summary: &str,
    evidence_notes: &str,
) -> laravel::Result<Value> {
    if !REPORT_CATEGORIES.contains(&category)
        || !matches!(target_type, "review" | "photograph" | "guide_profile" | "experience")
        || target_id.trim().is_empty()
        || target_id.len() > 160
    {
        return Err(invalid());
    }
    let clean_summary = clean_text(summary, 10, 300)?;
    let clean_evidence = clean_text(evidence_notes, 10, 2000)?;

    let db = mongo::database().await?;
    ensure_report_indexes(&db).await?;

    let mut resolved_guide_id = guide_id.to_owned();
    let mut resolved_guide_name = guide_name.to_owned();
    let mut resolved_guide_slug = guide_slug.to_owned();

    if target_type == "guide_profile" && resolved_guide_id.is_empty() {
        let profile = db
            .collection::<Document>("guide_profiles")
            .find_one(doc! { "slug": target_id })
            .await
            .map_err(database_error)?
            .ok_or_else(|| laravel::abort(404))?;
        resolved_guide_id = profile.get_str("user_id").unwrap_or("").to_owned();
        resolved_guide_name = profile.get_str("name").unwrap_or("").to_owned();
        resolved_guide_slug = profile.get_str("slug").unwrap_or("").to_owned();
    } else if target_type == "photograph" && resolved_guide_id.is_empty() {
        let photo = db
            .collection::<Document>("guide_gallery")
            .find_one(doc! { "id": target_id })
            .await
            .map_err(database_error)?
            .ok_or_else(|| laravel::abort(404))?;
        resolved_guide_id = photo.get_str("guide_id").unwrap_or("").to_owned();
    }

    let target_key = format!("{target_type}:{}", target_id.trim());
    if db
        .collection::<Document>("booking_reports")
        .find_one(
            doc! { "tourist_id": reporter_id, "target_key": &target_key, "category": category, "active_open": true },
        )
        .await
        .map_err(database_error)?
        .is_some()
    {
        return Err(conflict());
    }

    let id = new_id();
    let created = now();
    let doc = doc! {
        "_id": &id,
        "booking_id": "",
        "target_type": target_type,
        "target_id": target_id.trim(),
        "target_key": &target_key,
        "tourist_id": reporter_id,
        "tourist_name": reporter_name,
        "guide_id": &resolved_guide_id,
        "guide_name": &resolved_guide_name,
        "guide_slug": &resolved_guide_slug,
        "experience_title": experience_title,
        "category": category,
        "summary": &clean_summary,
        "evidence_notes": &clean_evidence,
        "status": "open",
        "active_open": true,
        "moderation_action": "",
        "admin_notes": "",
        "resolution_history": Bson::Array(vec![]),
        "created_at": created,
        "updated_at": created,
    };

    db.collection::<Document>("booking_reports")
        .insert_one(doc.clone())
        .await
        .map_err(database_error)?;
    db.collection::<Document>("audit_logs")
        .insert_one(doc! {
            "actor_id": reporter_id,
            "action": format!("content_report_submitted_{category}"),
            "resource": &id,
            "target_key": &target_key,
            "created_at": created,
        })
        .await
        .map_err(database_error)?;
    Ok(report_view(&doc))
}

pub async fn list_tourist_reports(tourist_id: &str) -> laravel::Result<Vec<Value>> {
    let mut cursor = mongo::database()
        .await?
        .collection::<Document>("booking_reports")
        .find(doc! { "tourist_id": tourist_id })
        .sort(doc! { "created_at": -1 })
        .limit(100)
        .await
        .map_err(database_error)?;
    let mut items = Vec::new();
    while cursor.advance().await.map_err(database_error)? {
        items.push(report_view(&cursor.deserialize_current().map_err(database_error)?));
    }
    Ok(items)
}

pub async fn list_admin_reports() -> laravel::Result<Vec<Value>> {
    let mut cursor = mongo::database()
        .await?
        .collection::<Document>("booking_reports")
        .find(doc! {})
        .sort(doc! { "created_at": -1 })
        .limit(100)
        .await
        .map_err(database_error)?;
    let mut items = Vec::new();
    while cursor.advance().await.map_err(database_error)? {
        items.push(report_view(&cursor.deserialize_current().map_err(database_error)?));
    }
    Ok(items)
}

/// Strictly moderates complaints, reviews, gallery photos, and guide profiles only — never modifies bookings.
pub async fn moderate_report(
    admin_id: &str,
    report_id: &str,
    status: &str,
    moderation_action: &str,
    admin_notes: &str,
) -> laravel::Result<Value> {
    if report_id.len() != 24
        || !report_id.bytes().all(|b| b.is_ascii_hexdigit())
        || !matches!(status, "under_review" | "resolved" | "dismissed")
        || !matches!(
            moderation_action,
            "note_recorded"
                | "warning_issued"
                | "guide_unpublished"
                | "review_hidden"
                | "review_restored"
                | "photo_removed"
        )
    {
        return Err(invalid());
    }
    let notes = clean_text(admin_notes, 5, 1000)?;
    let db = mongo::database().await?;
    let existing = db
        .collection::<Document>("booking_reports")
        .find_one(doc! { "_id": report_id })
        .await
        .map_err(database_error)?
        .ok_or_else(|| laravel::abort(404))?;

    let target_type = existing.get_str("target_type").unwrap_or("booking");
    let target_id = existing.get_str("target_id").unwrap_or("");
    if matches!(moderation_action, "review_hidden" | "review_restored") && target_type != "review" {
        return Err(invalid());
    }
    if moderation_action == "photo_removed" && target_type != "photograph" {
        return Err(invalid());
    }

    let timestamp = now();
    let active_open = status == "under_review";
    let history_entry = doc! {
        "status": status,
        "moderation_action": moderation_action,
        "notes": &notes,
        "actor_id": admin_id,
        "created_at": timestamp,
    };

    db.collection::<Document>("booking_reports")
        .update_one(
            doc! { "_id": report_id },
            doc! {
                "$set": {
                    "status": status,
                    "active_open": active_open,
                    "moderation_action": moderation_action,
                    "admin_notes": &notes,
                    "moderated_by": admin_id,
                    "updated_at": timestamp,
                },
                "$push": { "resolution_history": history_entry.clone() }
            },
        )
        .await
        .map_err(database_error)?;

    match moderation_action {
        "guide_unpublished" => {
            if let Ok(guide_id) = existing.get_str("guide_id") {
                db.collection::<Document>("guide_profiles")
                    .update_one(
                        doc! { "user_id": guide_id },
                        doc! { "$set": { "published": false, "updated_at": laravel::now().to_string() } },
                    )
                    .await
                    .map_err(database_error)?;
            }
        }
        "review_hidden" => {
            db.collection::<Document>("reviews")
                .update_one(
                    doc! { "_id": target_id },
                    doc! { "$set": { "status": "hidden", "updated_at": timestamp } },
                )
                .await
                .map_err(database_error)?;
        }
        "review_restored" => {
            db.collection::<Document>("reviews")
                .update_one(
                    doc! { "_id": target_id },
                    doc! { "$set": { "status": "published", "updated_at": timestamp } },
                )
                .await
                .map_err(database_error)?;
        }
        "photo_removed" => {
            db.collection::<Document>("guide_gallery")
                .delete_one(doc! { "id": target_id })
                .await
                .map_err(database_error)?;
        }
        _ => {}
    }

    db.collection::<Document>("audit_logs")
        .insert_one(doc! {
            "actor_id": admin_id,
            "action": format!("report_moderated_{status}_{moderation_action}"),
            "resource": report_id,
            "created_at": timestamp,
        })
        .await
        .map_err(database_error)?;

    let reloaded = db
        .collection::<Document>("booking_reports")
        .find_one(doc! { "_id": report_id })
        .await
        .map_err(database_error)?
        .unwrap_or(existing);
    Ok(report_view(&reloaded))
}
