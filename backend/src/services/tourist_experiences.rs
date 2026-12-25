use chrono::{FixedOffset, NaiveDate, Utc};
use laravel::http::UploadedFile;
use laravel::validation::invalid;
use mongodb::bson::{Bson, Document, doc};
use serde_json::{Value, json};

use crate::services::{media, mongo, public_catalog};

#[derive(Clone, Debug)]
pub struct TouristExperienceDraft {
    pub destination_slug: String,
    pub title: String,
    pub description: String,
    pub travel_date: String,
}

fn manila_today() -> String {
    let offset = FixedOffset::east_opt(8 * 3600).expect("UTC+8");
    Utc::now().with_timezone(&offset).format("%Y-%m-%d").to_string()
}

fn valid_travel_date(value: &str) -> bool {
    let trimmed = value.trim();
    if trimmed.len() != 10 {
        return false;
    }
    let Ok(parsed) = NaiveDate::parse_from_str(trimmed, "%Y-%m-%d") else {
        return false;
    };
    let formatted = parsed.format("%Y-%m-%d").to_string();
    formatted.as_str() >= "2000-01-01" && formatted <= manila_today()
}

async fn validate_draft(draft: &TouristExperienceDraft) -> laravel::Result<(String, String)> {
    let title = draft.title.trim();
    if title.len() < 3 || title.len() > 120 {
        invalid!(title => "Enter a title between 3 and 120 characters.");
    }
    let description = draft.description.trim();
    if description.len() < 20 || description.len() > 4000 {
        invalid!(description => "Write at least 20 characters (up to 4,000) describing your travel experience.");
    }
    if !valid_travel_date(&draft.travel_date) {
        invalid!(travel_date => "Choose a valid travel date that is not in the future.");
    }
    let dest_slug = draft.destination_slug.trim();
    let Some(destination) = public_catalog::detail("destinations", dest_slug).await? else {
        invalid!(destination_slug => "Choose a published Impasug-ong destination.");
    };
    let dest_title = destination.get_str("title").unwrap_or(dest_slug).to_owned();
    Ok((dest_slug.to_owned(), dest_title))
}

fn format_post(doc: &Document, viewer_id: &str) -> Value {
    let id = doc.get_str("id").unwrap_or("");
    let owner_id = doc.get_str("tourist_id").unwrap_or("");
    let photos: Vec<Value> = doc
        .get_array("photos")
        .map(|arr| {
            arr.iter()
                .filter_map(Bson::as_document)
                .map(|p| {
                    json!({
                        "id": p.get_str("id").unwrap_or(""),
                        "url": p.get_str("url").unwrap_or(""),
                        "alt": p.get_str("alt").unwrap_or(""),
                    })
                })
                .collect()
        })
        .unwrap_or_default();

    json!({
        "id": id,
        "tourist_name": doc.get_str("tourist_name").unwrap_or("Verified Tourist"),
        "destination_slug": doc.get_str("destination_slug").unwrap_or(""),
        "destination_title": doc.get_str("destination_title").unwrap_or(""),
        "title": doc.get_str("title").unwrap_or(""),
        "description": doc.get_str("description").unwrap_or(""),
        "travel_date": doc.get_str("travel_date").unwrap_or(""),
        "photos": photos,
        "created_at": doc.get_str("created_at").unwrap_or(""),
        "updated_at": doc.get_str("updated_at").unwrap_or(""),
        "is_owner": !viewer_id.is_empty() && owner_id == viewer_id,
    })
}

pub async fn list_for_tourist(
    viewer_id: &str,
    search: Option<&str>,
    destination: Option<&str>,
    mine_only: bool,
    page: u32,
) -> laravel::Result<Value> {
    let db = mongo::database().await?;
    let mut filter = Document::new();
    if mine_only {
        filter.insert("tourist_id", viewer_id);
    }
    if let Some(dest) = destination.map(str::trim).filter(|s| !s.is_empty()) {
        filter.insert("destination_slug", dest);
    }
    if let Some(term) = search.map(str::trim).filter(|s| !s.is_empty()) {
        let escaped: String = term
            .chars()
            .flat_map(|c| {
                if "\\.*+?^${}()|[]".contains(c) {
                    vec!['\\', c]
                } else {
                    vec![c]
                }
            })
            .collect();
        filter.insert(
            "$or",
            Bson::Array(vec![
                doc! { "title": { "$regex": &escaped, "$options": "i" } }.into(),
                doc! { "description": { "$regex": &escaped, "$options": "i" } }.into(),
                doc! { "destination_title": { "$regex": &escaped, "$options": "i" } }.into(),
            ]),
        );
    }

    let safe_page = page.clamp(1, 100);
    let mut cursor = db
        .collection::<Document>("tourist_experiences")
        .find(filter)
        .sort(doc! { "created_at": -1, "id": -1 })
        .skip(u64::from(safe_page - 1) * 12)
        .limit(13)
        .await
        .map_err(db_error)?;

    let mut posts = Vec::new();
    while cursor.advance().await.map_err(db_error)? {
        let item = cursor.deserialize_current().map_err(db_error)?;
        posts.push(format_post(&item, viewer_id));
    }
    let has_more = posts.len() > 12;
    posts.truncate(12);

    let destinations = published_destination_options(&db).await?;
    Ok(json!({
        "data": posts,
        "page": safe_page,
        "has_more": has_more,
        "destinations": destinations,
    }))
}

pub async fn published_destination_options(db: &mongodb::Database) -> laravel::Result<Vec<Value>> {
    let mut cursor = db
        .collection::<Document>("destinations")
        .find(doc! { "published": true, "archived": { "$ne": true }, "closed": { "$ne": true } })
        .sort(doc! { "title": 1 })
        .limit(100)
        .await
        .map_err(db_error)?;
    let mut options = Vec::new();
    while cursor.advance().await.map_err(db_error)? {
        let item = cursor.deserialize_current().map_err(db_error)?;
        if let (Ok(slug), Ok(title)) = (item.get_str("slug"), item.get_str("title")) {
            options.push(json!({
                "slug": slug,
                "title": title,
                "location": item.get_str("location").unwrap_or(""),
            }));
        }
    }
    Ok(options)
}

pub async fn get_for_tourist(viewer_id: &str, id: &str) -> laravel::Result<Option<Value>> {
    if id.is_empty() || id.len() > 64 || !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
        return Ok(None);
    }
    let found = mongo::database()
        .await?
        .collection::<Document>("tourist_experiences")
        .find_one(doc! { "id": id })
        .await
        .map_err(db_error)?;
    Ok(found.as_ref().map(|doc| format_post(doc, viewer_id)))
}

pub async fn create(tourist_id: &str, tourist_name: &str, draft: TouristExperienceDraft) -> laravel::Result<Value> {
    let (dest_slug, dest_title) = validate_draft(&draft).await?;
    let db = mongo::database().await?;
    let collection = db.collection::<Document>("tourist_experiences");
    let _ = collection
        .create_index(
            mongodb::IndexModel::builder()
                .keys(doc! { "id": 1 })
                .options(mongodb::options::IndexOptions::builder().unique(true).build())
                .build(),
        )
        .await;

    let id = mongodb::bson::oid::ObjectId::new().to_hex();
    let stamp = Utc::now().to_rfc3339();
    let record = doc! {
        "id": &id,
        "tourist_id": tourist_id,
        "tourist_name": tourist_name.trim(),
        "destination_slug": &dest_slug,
        "destination_title": &dest_title,
        "title": draft.title.trim(),
        "description": draft.description.trim(),
        "travel_date": draft.travel_date.trim(),
        "photos": Bson::Array(Vec::new()),
        "created_at": &stamp,
        "updated_at": &stamp,
    };
    collection.insert_one(&record).await.map_err(db_error)?;
    Ok(format_post(&record, tourist_id))
}

pub async fn update(tourist_id: &str, id: &str, draft: TouristExperienceDraft) -> laravel::Result<Value> {
    let db = mongo::database().await?;
    let collection = db.collection::<Document>("tourist_experiences");
    let existing = collection
        .find_one(doc! { "id": id })
        .await
        .map_err(db_error)?
        .ok_or_else(|| laravel::abort(404))?;
    if existing.get_str("tourist_id").unwrap_or("") != tourist_id {
        return Err(laravel::abort(403));
    }

    let (dest_slug, dest_title) = validate_draft(&draft).await?;
    let stamp = Utc::now().to_rfc3339();
    collection
        .update_one(
            doc! { "id": id, "tourist_id": tourist_id },
            doc! {
                "$set": {
                    "destination_slug": &dest_slug,
                    "destination_title": &dest_title,
                    "title": draft.title.trim(),
                    "description": draft.description.trim(),
                    "travel_date": draft.travel_date.trim(),
                    "updated_at": &stamp,
                }
            },
        )
        .await
        .map_err(db_error)?;

    let refreshed = collection
        .find_one(doc! { "id": id })
        .await
        .map_err(db_error)?
        .ok_or_else(|| laravel::abort(404))?;
    Ok(format_post(&refreshed, tourist_id))
}

pub async fn delete(tourist_id: &str, id: &str) -> laravel::Result<bool> {
    let db = mongo::database().await?;
    let collection = db.collection::<Document>("tourist_experiences");
    let existing = collection
        .find_one(doc! { "id": id })
        .await
        .map_err(db_error)?
        .ok_or_else(|| laravel::abort(404))?;
    if existing.get_str("tourist_id").unwrap_or("") != tourist_id {
        return Err(laravel::abort(403));
    }

    let deleted = collection
        .delete_one(doc! { "id": id, "tourist_id": tourist_id })
        .await
        .map_err(db_error)?;
    if deleted.deleted_count == 0 {
        return Err(laravel::abort(404));
    }

    let mut cleanup_pending = false;
    if let Ok(photos) = existing.get_array("photos") {
        for entry in photos.iter().filter_map(Bson::as_document) {
            if let Ok(key) = entry.get_str("key") {
                cleanup_pending |= media::delete_unreferenced_photo(key).await;
            }
        }
    }
    Ok(cleanup_pending)
}

pub async fn add_photo(tourist_id: &str, id: &str, photo: UploadedFile, alt: &str) -> laravel::Result<Value> {
    let db = mongo::database().await?;
    let collection = db.collection::<Document>("tourist_experiences");
    let existing = collection
        .find_one(doc! { "id": id })
        .await
        .map_err(db_error)?
        .ok_or_else(|| laravel::abort(404))?;
    if existing.get_str("tourist_id").unwrap_or("") != tourist_id {
        return Err(laravel::abort(403));
    }
    let current_count = existing.get_array("photos").map(Vec::len).unwrap_or(0);
    if current_count >= 6 {
        invalid!(photo => "Each travel experience can include up to 6 photographs.");
    }

    let photo_id = mongodb::bson::oid::ObjectId::new().to_hex();
    let (key, url) = media::store_photo(photo, "tourist-experiences", tourist_id, &photo_id).await?;
    let entry = doc! {
        "id": &photo_id,
        "key": &key,
        "url": &url,
        "alt": alt.trim(),
    };
    let result = collection
        .update_one(
            doc! {
                "id": id,
                "tourist_id": tourist_id,
                "$expr": { "$lt": [{ "$size": { "$ifNull": ["$photos", []] } }, 6] },
            },
            doc! {
                "$push": { "photos": entry },
                "$set": { "updated_at": Utc::now().to_rfc3339() },
            },
        )
        .await;
    let result = match result {
        Ok(result) => result,
        Err(error) => {
            media::delete_unreferenced_photo(&key).await;
            return Err(db_error(error));
        }
    };
    if result.matched_count == 0 {
        media::delete_unreferenced_photo(&key).await;
        let current = collection
            .find_one(doc! { "id": id, "tourist_id": tourist_id })
            .await
            .map_err(db_error)?;
        if current.is_some() {
            invalid!(photo => "Each travel experience can include up to 6 photographs.");
        }
        return Err(laravel::abort(404));
    }

    Ok(json!({ "id": photo_id, "url": url, "alt": alt.trim() }))
}

pub async fn replace_photo(
    tourist_id: &str,
    id: &str,
    photo_id: &str,
    photo: UploadedFile,
    alt: &str,
) -> laravel::Result<Value> {
    let db = mongo::database().await?;
    let collection = db.collection::<Document>("tourist_experiences");
    let existing = collection
        .find_one(doc! { "id": id })
        .await
        .map_err(db_error)?
        .ok_or_else(|| laravel::abort(404))?;
    if existing.get_str("tourist_id").unwrap_or("") != tourist_id {
        return Err(laravel::abort(403));
    }
    let old = existing
        .get_array("photos")
        .ok()
        .and_then(|photos| {
            photos
                .iter()
                .filter_map(Bson::as_document)
                .find(|entry| entry.get_str("id").ok() == Some(photo_id))
        })
        .cloned()
        .ok_or_else(|| laravel::abort(404))?;
    let old_key = old.get_str("key").map_err(|_| laravel::abort(503))?.to_owned();

    let (new_key, new_url) = media::store_photo(photo, "tourist-experiences", tourist_id, photo_id).await?;
    let result = collection
        .update_one(
            doc! { "id": id, "tourist_id": tourist_id, "photos.id": photo_id },
            doc! {
                "$set": {
                    "photos.$.key": &new_key,
                    "photos.$.url": &new_url,
                    "photos.$.alt": alt.trim(),
                    "updated_at": Utc::now().to_rfc3339(),
                }
            },
        )
        .await;
    let result = match result {
        Ok(result) => result,
        Err(error) => {
            media::delete_unreferenced_photo(&new_key).await;
            return Err(db_error(error));
        }
    };
    if result.matched_count == 0 {
        media::delete_unreferenced_photo(&new_key).await;
        return Err(laravel::abort(404));
    }
    let cleanup_pending = media::delete_unreferenced_photo(&old_key).await;
    Ok(json!({
        "id": photo_id,
        "url": new_url,
        "alt": alt.trim(),
        "cleanup_pending": cleanup_pending
    }))
}

pub async fn remove_photo(tourist_id: &str, id: &str, photo_id: &str) -> laravel::Result<()> {
    let db = mongo::database().await?;
    let collection = db.collection::<Document>("tourist_experiences");
    let existing = collection
        .find_one(doc! { "id": id })
        .await
        .map_err(db_error)?
        .ok_or_else(|| laravel::abort(404))?;
    if existing.get_str("tourist_id").unwrap_or("") != tourist_id {
        return Err(laravel::abort(403));
    }
    let mut removed_entry = None;
    if let Ok(photos) = existing.get_array("photos") {
        for entry in photos.iter().filter_map(Bson::as_document) {
            if entry.get_str("id").unwrap_or("") == photo_id {
                removed_entry = Some(entry.clone());
            }
        }
    }
    let Some(entry) = removed_entry else {
        return Err(laravel::abort(404));
    };
    let key = entry.get_str("key").map_err(|_| laravel::abort(503))?.to_owned();
    let result = collection
        .update_one(
            doc! { "id": id, "tourist_id": tourist_id, "photos.id": photo_id },
            doc! {
                "$pull": { "photos": { "id": photo_id } },
                "$set": { "updated_at": Utc::now().to_rfc3339() },
            },
        )
        .await
        .map_err(db_error)?;
    if result.matched_count == 0 {
        return Err(laravel::abort(404));
    }
    if let Err(error) = media::delete_photo(&key).await {
        collection
            .update_one(
                doc! { "id": id, "tourist_id": tourist_id },
                doc! { "$addToSet": { "photos": entry } },
            )
            .await
            .map_err(db_error)?;
        return Err(error);
    }
    Ok(())
}

fn db_error(error: mongodb::error::Error) -> laravel::Error {
    tracing::error!(%error, "Tourist experiences operation failed");
    laravel::abort(503)
}

#[cfg(test)]
mod tests {
    use super::valid_travel_date;

    #[test]
    fn validates_past_and_rejects_future_or_malformed_dates() {
        assert!(valid_travel_date("2025-05-14"));
        assert!(!valid_travel_date("2099-01-01"));
        assert!(!valid_travel_date("2025-02-30"));
        assert!(!valid_travel_date("not-a-date"));
    }
}
