use mongodb::bson::{DateTime as BsonDateTime, Document, doc};
use mongodb::options::IndexOptions;
use mongodb::{Database, IndexModel};
use serde_json::{Value, json};

use crate::services::bookings::{conflict, database_error, invalid, new_id, now};
use crate::services::{mongo, reports};

const DEFAULT_REVIEW_EDIT_DAYS: i64 = 14;
const MAX_REVIEW_EDITS: i32 = 3;

fn edit_window_days() -> i64 {
    std::env::var("REVIEW_EDIT_DAYS")
        .ok()
        .and_then(|v| v.parse::<i64>().ok())
        .filter(|v| (1..=90).contains(v))
        .unwrap_or(DEFAULT_REVIEW_EDIT_DAYS)
}

fn clean_comment(value: &str) -> laravel::Result<String> {
    let trimmed = value.trim();
    let count = trimmed.chars().count();
    if !(10..=1500).contains(&count)
        || trimmed
            .chars()
            .any(|ch| ch.is_control() && !matches!(ch, '\n' | '\r' | '\t'))
    {
        return Err(invalid());
    }
    Ok(trimmed.to_owned())
}

pub async fn ensure_review_indexes(db: &Database) -> laravel::Result<()> {
    db.collection::<Document>("reviews")
        .create_index(
            IndexModel::builder()
                .keys(doc! { "booking_id": 1 })
                .options(IndexOptions::builder().unique(true).build())
                .build(),
        )
        .await
        .map_err(database_error)?;
    db.collection::<Document>("reviews")
        .create_index(
            IndexModel::builder()
                .keys(doc! { "guide_id": 1, "status": 1, "created_at": -1 })
                .build(),
        )
        .await
        .map_err(database_error)?;
    db.collection::<Document>("review_reports")
        .create_index(
            IndexModel::builder()
                .keys(doc! { "reporter_id": 1, "review_id": 1 })
                .options(IndexOptions::builder().unique(true).build())
                .build(),
        )
        .await
        .map_err(database_error)?;
    Ok(())
}

fn review_view(doc: &Document) -> Value {
    let editable_until = doc.get_datetime("editable_until").ok();
    let can_edit = doc.get_str("status").unwrap_or("") == "published"
        && doc.get_i32("edit_count").unwrap_or(0) < MAX_REVIEW_EDITS
        && editable_until.is_some_and(|deadline| deadline >= &now());
    json!({
        "id": doc.get_str("_id").unwrap_or(""),
        "booking_id": doc.get_str("booking_id").unwrap_or(""),
        "guide_slug": doc.get_str("guide_slug").unwrap_or(""),
        "guide_name": doc.get_str("guide_name").unwrap_or(""),
        "experience_slug": doc.get_str("experience_slug").unwrap_or(""),
        "experience_title": doc.get_str("experience_title").unwrap_or(""),
        "tourist_name": doc.get_str("tourist_name").unwrap_or(""),
        "rating": doc.get_i32("rating").unwrap_or(0),
        "comment": doc.get_str("comment").unwrap_or(""),
        "status": doc.get_str("status").unwrap_or("published"),
        "edit_count": doc.get_i32("edit_count").unwrap_or(0),
        "can_edit": can_edit,
        "editable_until": editable_until.map(|d| d.to_string()),
        "created_at": doc.get_datetime("created_at").ok().map(|d| d.to_string()),
        "updated_at": doc.get_datetime("updated_at").ok().map(|d| d.to_string()),
    })
}

pub async fn submit_review(
    tourist_id: &str,
    tourist_name: &str,
    booking_id: &str,
    rating: i32,
    comment: &str,
) -> laravel::Result<Value> {
    if booking_id.len() != 24 || !booking_id.bytes().all(|b| b.is_ascii_hexdigit()) || !(1..=5).contains(&rating) {
        return Err(invalid());
    }
    let clean = clean_comment(comment)?;

    let db = mongo::database().await?;
    ensure_review_indexes(&db).await?;

    let booking = db
        .collection::<Document>("tourist_bookings")
        .find_one(doc! { "_id": booking_id, "tourist_id": tourist_id })
        .await
        .map_err(database_error)?
        .ok_or_else(|| laravel::abort(404))?;

    if booking.get_str("status").unwrap_or("") != "completed" {
        return Err(conflict());
    }
    let guide_id = booking.get_str("guide_id").map_err(|_| invalid())?;
    if guide_id == tourist_id {
        return Err(laravel::abort(403));
    }
    if db
        .collection::<Document>("tour_completions")
        .find_one(doc! { "_id": booking_id })
        .await
        .map_err(database_error)?
        .is_none()
    {
        return Err(conflict());
    }

    let id = new_id();
    let created = now();
    let editable_until = BsonDateTime::from_millis(created.timestamp_millis() + edit_window_days() * 86_400_000);
    let display_author = tourist_name
        .split_whitespace()
        .next()
        .filter(|s| !s.is_empty())
        .unwrap_or("Verified Traveler");

    let doc = doc! {
        "_id": &id,
        "booking_id": booking_id,
        "tourist_id": tourist_id,
        "tourist_name": display_author,
        "guide_id": guide_id,
        "guide_slug": booking.get_str("guide_slug").unwrap_or(""),
        "guide_name": booking.get_str("guide_name").unwrap_or(""),
        "experience_slug": booking.get_str("experience_slug").unwrap_or(""),
        "experience_title": booking.get_str("experience_title").unwrap_or(""),
        "rating": rating,
        "comment": &clean,
        "status": "published",
        "booking_status": "completed",
        "verified_booking": true,
        "edit_count": 0_i32,
        "editable_until": editable_until,
        "created_at": created,
        "updated_at": created,
    };

    db.collection::<Document>("reviews")
        .insert_one(doc.clone())
        .await
        .map_err(database_error)?;
    db.collection::<Document>("audit_logs")
        .insert_one(doc! {
            "actor_id": tourist_id,
            "action": "review_submitted",
            "resource": &id,
            "booking_id": booking_id,
            "created_at": created,
        })
        .await
        .map_err(database_error)?;

    Ok(review_view(&doc))
}

pub async fn update_review(tourist_id: &str, review_id: &str, rating: i32, comment: &str) -> laravel::Result<Value> {
    if review_id.len() != 24 || !review_id.bytes().all(|b| b.is_ascii_hexdigit()) || !(1..=5).contains(&rating) {
        return Err(invalid());
    }
    let clean = clean_comment(comment)?;
    let db = mongo::database().await?;
    let existing = db
        .collection::<Document>("reviews")
        .find_one(doc! { "_id": review_id, "tourist_id": tourist_id })
        .await
        .map_err(database_error)?
        .ok_or_else(|| laravel::abort(404))?;

    let edit_count = existing.get_i32("edit_count").unwrap_or(0);
    let editable = existing.get_str("status").unwrap_or("") == "published"
        && edit_count < MAX_REVIEW_EDITS
        && existing.get_datetime("editable_until").is_ok_and(|d| d >= &now());
    if !editable {
        return Err(conflict());
    }

    let updated_at = now();
    let updates = doc! {
        "rating": rating,
        "comment": &clean,
        "edit_count": edit_count + 1,
        "updated_at": updated_at,
    };
    let res = db
        .collection::<Document>("reviews")
        .update_one(
            doc! { "_id": review_id, "tourist_id": tourist_id, "edit_count": edit_count, "status": "published" },
            doc! { "$set": updates.clone() },
        )
        .await
        .map_err(database_error)?;
    if res.matched_count != 1 {
        return Err(conflict());
    }
    db.collection::<Document>("audit_logs")
        .insert_one(doc! {
            "actor_id": tourist_id,
            "action": "review_edited",
            "resource": review_id,
            "created_at": updated_at,
        })
        .await
        .map_err(database_error)?;

    let mut next = existing;
    next.extend(updates);
    Ok(review_view(&next))
}

pub async fn list_tourist_reviews_and_eligible(tourist_id: &str) -> laravel::Result<Value> {
    let db = mongo::database().await?;
    let mut rev_cursor = db
        .collection::<Document>("reviews")
        .find(doc! { "tourist_id": tourist_id })
        .sort(doc! { "created_at": -1 })
        .limit(100)
        .await
        .map_err(database_error)?;
    let mut reviewed_bookings = std::collections::BTreeSet::new();
    let mut reviews = Vec::new();
    while rev_cursor.advance().await.map_err(database_error)? {
        let item = rev_cursor.deserialize_current().map_err(database_error)?;
        if let Ok(bid) = item.get_str("booking_id") {
            reviewed_bookings.insert(bid.to_owned());
        }
        reviews.push(review_view(&item));
    }

    let mut book_cursor = db
        .collection::<Document>("tourist_bookings")
        .find(doc! { "tourist_id": tourist_id, "status": "completed" })
        .sort(doc! { "completed_at": -1 })
        .limit(100)
        .await
        .map_err(database_error)?;
    let mut eligible = Vec::new();
    while book_cursor.advance().await.map_err(database_error)? {
        let item = book_cursor.deserialize_current().map_err(database_error)?;
        let bid = item.get_str("_id").unwrap_or("");
        if !bid.is_empty() && !reviewed_bookings.contains(bid) {
            eligible.push(json!({
                "booking_id": bid,
                "experience_title": item.get_str("experience_title").unwrap_or(""),
                "guide_name": item.get_str("guide_name").unwrap_or(""),
                "date": item.get_str("date").unwrap_or(""),
            }));
        }
    }

    Ok(json!({ "reviews": reviews, "eligible_bookings": eligible }))
}

pub async fn guide_rating_summary(guide_id: &str) -> laravel::Result<Value> {
    let mut cursor = mongo::database()
        .await?
        .collection::<Document>("reviews")
        .find(doc! {
            "guide_id": guide_id,
            "status": "published",
            "booking_status": "completed",
            "verified_booking": true,
        })
        .await
        .map_err(database_error)?;
    let mut sum = 0_i64;
    let mut count = 0_i64;
    while cursor.advance().await.map_err(database_error)? {
        let item = cursor.deserialize_current().map_err(database_error)?;
        let rating = i64::from(item.get_i32("rating").unwrap_or(0));
        if (1..=5).contains(&rating) {
            sum += rating;
            count += 1;
        }
    }
    let average = if count > 0 {
        Some(((sum as f64 / count as f64) * 10.0).round() / 10.0)
    } else {
        None
    };
    Ok(json!({ "average_rating": average, "review_count": count }))
}

pub async fn report_review(
    reporter_id: &str,
    reporter_name: &str,
    review_id: &str,
    reason: &str,
) -> laravel::Result<Value> {
    if review_id.len() != 24 || !review_id.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(invalid());
    }
    let clean_reason = clean_comment(reason)?;
    let db = mongo::database().await?;
    ensure_review_indexes(&db).await?;

    let review = db
        .collection::<Document>("reviews")
        .find_one(doc! { "_id": review_id, "status": "published" })
        .await
        .map_err(database_error)?
        .ok_or_else(|| laravel::abort(404))?;

    let rr_id = new_id();
    db.collection::<Document>("review_reports")
        .insert_one(doc! {
            "_id": &rr_id,
            "review_id": review_id,
            "reporter_id": reporter_id,
            "reason": &clean_reason,
            "created_at": now(),
        })
        .await
        .map_err(database_error)?;

    reports::submit_content_report(
        reporter_id,
        reporter_name,
        "inappropriate_review",
        "review",
        review_id,
        review.get_str("guide_id").unwrap_or(""),
        review.get_str("guide_name").unwrap_or(""),
        review.get_str("guide_slug").unwrap_or(""),
        review.get_str("experience_title").unwrap_or(""),
        &format!(
            "Reported review ({}/5): {}",
            review.get_i32("rating").unwrap_or(0),
            review
                .get_str("comment")
                .unwrap_or("")
                .chars()
                .take(80)
                .collect::<String>()
        ),
        &clean_reason,
    )
    .await
}
