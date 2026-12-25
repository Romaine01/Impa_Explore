use chrono::Utc;
use laravel::http::UploadedFile;
use laravel::validation::invalid;
use mongodb::bson::{Document, doc};
use serde_json::{Value, json};

use crate::services::{media, mongo};

#[derive(Clone, Debug)]
pub struct GuideDestinationDraft {
    pub title: String,
    pub summary: Option<String>,
    pub description: String,
    pub location: String,
    pub category: String,
    pub activities: Option<String>,
    pub accessibility: Option<String>,
}

pub fn slugify(title: &str) -> String {
    title
        .to_ascii_lowercase()
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

/// Normalizes destination names so "Mt. Kulago", "Impasug-ong Mount Kulago", and "Mount Kulago"
/// resolve to the same canonical key ("mount kulago").
pub fn normalize_place_name(value: &str) -> String {
    let raw_tokens: Vec<String> = value
        .to_ascii_lowercase()
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|s| !s.is_empty())
        .map(|token| match token {
            "mt" | "mnt" => "mount".to_owned(),
            "brgy" => "barangay".to_owned(),
            other => other.to_owned(),
        })
        .collect();

    // Strip redundant municipality qualifier tokens ("impasugong" or "impasug"+"ong") when other words remain
    let mut filtered = Vec::new();
    let mut idx = 0;
    while idx < raw_tokens.len() {
        if raw_tokens[idx] == "impasugong" || raw_tokens[idx] == "bukidnon" {
            idx += 1;
            continue;
        }
        if idx + 1 < raw_tokens.len() && raw_tokens[idx] == "impasug" && raw_tokens[idx + 1] == "ong" {
            idx += 2;
            continue;
        }
        filtered.push(raw_tokens[idx].clone());
        idx += 1;
    }

    if filtered.is_empty() {
        raw_tokens.join(" ")
    } else {
        filtered.join(" ")
    }
}

pub fn normalize_location(value: &str) -> String {
    let tokens: Vec<String> = value
        .to_ascii_lowercase()
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|s| !s.is_empty())
        .filter(|s| !matches!(*s, "impasugong" | "impasug" | "ong" | "bukidnon" | "philippines"))
        .map(|token| match token {
            "brgy" | "bgy" => "barangay".to_owned(),
            "pob" => "poblacion".to_owned(),
            other => other.to_owned(),
        })
        .collect();
    tokens.join(" ")
}

async fn assert_no_duplicate(
    db: &mongodb::Database,
    candidate_slug: &str,
    norm_name: &str,
    norm_loc: &str,
    exclude_slug: Option<&str>,
) -> laravel::Result<()> {
    let mut cursor = db
        .collection::<Document>("destinations")
        .find(doc! { "archived": { "$ne": true } })
        .limit(300)
        .await
        .map_err(db_error)?;

    while cursor.advance().await.map_err(db_error)? {
        let existing = cursor.deserialize_current().map_err(db_error)?;
        let existing_slug = existing.get_str("slug").unwrap_or("");
        if exclude_slug.is_some_and(|ex| ex == existing_slug) {
            continue;
        }
        let existing_title = existing.get_str("title").unwrap_or("");
        let existing_norm_name = existing
            .get_str("normalized_name")
            .map(str::to_owned)
            .unwrap_or_else(|_| normalize_place_name(existing_title));
        let existing_norm_loc = existing
            .get_str("normalized_location")
            .map(str::to_owned)
            .unwrap_or_else(|_| normalize_location(existing.get_str("location").unwrap_or("")));

        let same_slug = !candidate_slug.is_empty() && candidate_slug == existing_slug;
        let same_name = !norm_name.is_empty() && norm_name == existing_norm_name;
        let overlapping_name_in_same_barangay = !norm_name.is_empty()
            && !norm_loc.is_empty()
            && norm_loc == existing_norm_loc
            && (existing_norm_name.contains(norm_name) || norm_name.contains(&existing_norm_name));

        if same_slug || same_name || overlapping_name_in_same_barangay {
            invalid!(title => "A matching Impasug-ong destination already exists or is awaiting verification.");
        }
    }
    Ok(())
}

fn validate_fields(draft: &GuideDestinationDraft) -> laravel::Result<(String, String, String, String)> {
    let title = draft.title.trim();
    let slug = slugify(title);
    if title.len() < 3 || title.len() > 120 || slug.is_empty() {
        invalid!(title => "Enter a destination name between 3 and 120 characters.");
    }
    let description = draft.description.trim();
    if description.len() < 20 || description.len() > 4000 {
        invalid!(description => "Describe the destination in 20 to 4,000 characters.");
    }
    let location = draft.location.trim();
    if location.len() < 3 || location.len() > 200 {
        invalid!(location => "Specify the barangay or location in Impasug-ong.");
    }
    let category = draft.category.trim();
    if category.len() < 2 || category.len() > 120 {
        invalid!(category => "Specify a destination category.");
    }
    let summary = draft
        .summary
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.chars().take(160).collect::<String>())
        .unwrap_or_else(|| description.chars().take(155).collect::<String>());
    let norm_name = normalize_place_name(title);
    let norm_loc = normalize_location(location);
    Ok((slug, summary, norm_name, norm_loc))
}

fn format_submission(doc: &Document) -> Value {
    json!({
        "slug": doc.get_str("slug").unwrap_or(""),
        "title": doc.get_str("title").unwrap_or(""),
        "summary": doc.get_str("summary").unwrap_or(""),
        "description": doc.get_str("description").unwrap_or(""),
        "location": doc.get_str("location").unwrap_or(""),
        "category": doc.get_str("category").unwrap_or(""),
        "activities": doc.get_str("activities").unwrap_or(""),
        "accessibility": doc.get_str("accessibility").unwrap_or(""),
        "cover_image": doc.get_str("cover_image").ok(),
        "cover_alt": doc.get_str("cover_alt").ok(),
        "published": doc.get_bool("published").unwrap_or(false),
        "verification_status": doc.get_str("verification_status").unwrap_or(if doc.get_bool("published").unwrap_or(false) { "verified" } else { "pending_review" }),
        "updated_at": doc.get_str("updated_at").unwrap_or(""),
    })
}

pub async fn list_for_guide(guide_id: &str) -> laravel::Result<Value> {
    let db = mongo::database().await?;
    let collection = db.collection::<Document>("destinations");

    let mut pub_cursor = collection
        .find(doc! { "published": true, "archived": { "$ne": true }, "closed": { "$ne": true } })
        .sort(doc! { "title": 1 })
        .limit(100)
        .await
        .map_err(db_error)?;
    let mut published = Vec::new();
    while pub_cursor.advance().await.map_err(db_error)? {
        let item = pub_cursor.deserialize_current().map_err(db_error)?;
        published.push(json!({
            "slug": item.get_str("slug").unwrap_or(""),
            "title": item.get_str("title").unwrap_or(""),
            "location": item.get_str("location").unwrap_or(""),
            "category": item.get_str("category").unwrap_or(""),
        }));
    }

    let mut sub_cursor = collection
        .find(doc! { "submitted_by_guide_id": guide_id, "archived": { "$ne": true } })
        .sort(doc! { "updated_at": -1 })
        .limit(50)
        .await
        .map_err(db_error)?;
    let mut submissions = Vec::new();
    while sub_cursor.advance().await.map_err(db_error)? {
        let item = sub_cursor.deserialize_current().map_err(db_error)?;
        submissions.push(format_submission(&item));
    }

    Ok(json!({
        "published": published,
        "submissions": submissions,
    }))
}

pub async fn submit(guide_id: &str, guide_name: &str, draft: GuideDestinationDraft) -> laravel::Result<Value> {
    let (slug, summary, norm_name, norm_loc) = validate_fields(&draft)?;
    let db = mongo::database().await?;
    assert_no_duplicate(&db, &slug, &norm_name, &norm_loc, None).await?;

    let collection = db.collection::<Document>("destinations");
    let _ = collection
        .create_index(
            mongodb::IndexModel::builder()
                .keys(doc! { "slug": 1 })
                .options(mongodb::options::IndexOptions::builder().unique(true).build())
                .build(),
        )
        .await;

    let stamp = Utc::now().to_rfc3339();
    let record = doc! {
        "slug": &slug,
        "title": draft.title.trim(),
        "normalized_name": &norm_name,
        "normalized_location": &norm_loc,
        "summary": &summary,
        "description": draft.description.trim(),
        "location": draft.location.trim(),
        "category": draft.category.trim(),
        "activities": draft.activities.unwrap_or_default().trim().to_owned(),
        "accessibility": draft.accessibility.unwrap_or_default().trim().to_owned(),
        "transportation": "",
        "safety_reminders": "",
        "entrance_information": "",
        "published": false,
        "archived": false,
        "closed": false,
        "verification_status": "pending_review",
        "submitted_by_guide_id": guide_id,
        "submitted_by_guide_name": guide_name.trim(),
        "created_by": guide_id,
        "updated_at": &stamp,
    };
    collection.insert_one(&record).await.map_err(db_error)?;
    Ok(format_submission(&record))
}

pub async fn update_pending(guide_id: &str, slug: &str, draft: GuideDestinationDraft) -> laravel::Result<Value> {
    let (_candidate_slug, summary, norm_name, norm_loc) = validate_fields(&draft)?;
    let db = mongo::database().await?;
    let collection = db.collection::<Document>("destinations");
    let existing = collection
        .find_one(doc! { "slug": slug, "archived": { "$ne": true } })
        .await
        .map_err(db_error)?
        .ok_or_else(|| laravel::abort(404))?;
    if existing.get_str("submitted_by_guide_id").unwrap_or("") != guide_id {
        return Err(laravel::abort(403));
    }
    if existing.get_bool("published").unwrap_or(false) {
        invalid!(title => "Published destinations are managed through platform verification and cannot be edited directly.");
    }

    assert_no_duplicate(&db, slug, &norm_name, &norm_loc, Some(slug)).await?;
    let stamp = Utc::now().to_rfc3339();
    collection
        .update_one(
            doc! { "slug": slug, "submitted_by_guide_id": guide_id, "published": false },
            doc! {
                "$set": {
                    "title": draft.title.trim(),
                    "normalized_name": &norm_name,
                    "normalized_location": &norm_loc,
                    "summary": &summary,
                    "description": draft.description.trim(),
                    "location": draft.location.trim(),
                    "category": draft.category.trim(),
                    "activities": draft.activities.unwrap_or_default().trim().to_owned(),
                    "accessibility": draft.accessibility.unwrap_or_default().trim().to_owned(),
                    "verification_status": "pending_review",
                    "updated_at": &stamp,
                }
            },
        )
        .await
        .map_err(db_error)?;

    let updated = collection
        .find_one(doc! { "slug": slug })
        .await
        .map_err(db_error)?
        .ok_or_else(|| laravel::abort(404))?;
    Ok(format_submission(&updated))
}

pub async fn withdraw(guide_id: &str, slug: &str) -> laravel::Result<()> {
    let db = mongo::database().await?;
    let collection = db.collection::<Document>("destinations");
    let existing = collection
        .find_one(doc! { "slug": slug, "archived": { "$ne": true } })
        .await
        .map_err(db_error)?
        .ok_or_else(|| laravel::abort(404))?;
    if existing.get_str("submitted_by_guide_id").unwrap_or("") != guide_id {
        return Err(laravel::abort(403));
    }
    if existing.get_bool("published").unwrap_or(false) {
        return Err(laravel::abort(403));
    }
    let deleted = collection
        .delete_one(doc! { "slug": slug, "submitted_by_guide_id": guide_id, "published": false })
        .await
        .map_err(db_error)?;
    if deleted.deleted_count == 0 {
        return Err(laravel::abort(404));
    }
    if let Some(cover_key) = existing.get_str("cover_key").ok().map(str::to_owned)
        && let Err(error) = media::delete_photo(&cover_key).await
    {
        collection.insert_one(existing.clone()).await.map_err(db_error)?;
        return Err(error);
    }
    Ok(())
}

pub async fn upload_cover(guide_id: &str, slug: &str, photo: UploadedFile, alt: &str) -> laravel::Result<Value> {
    let db = mongo::database().await?;
    let collection = db.collection::<Document>("destinations");
    let existing = collection
        .find_one(doc! { "slug": slug, "archived": { "$ne": true } })
        .await
        .map_err(db_error)?
        .ok_or_else(|| laravel::abort(404))?;
    if existing.get_str("submitted_by_guide_id").unwrap_or("") != guide_id
        || existing.get_bool("published").unwrap_or(false)
    {
        return Err(laravel::abort(403));
    }
    let (key, url) = media::store_photo(photo, "guide-destinations", guide_id, slug).await?;
    let mut filter = doc! { "slug": slug, "submitted_by_guide_id": guide_id, "published": false };
    if let Ok(old_key) = existing.get_str("cover_key") {
        filter.insert("cover_key", old_key);
    } else {
        filter.insert("cover_key", doc! { "$exists": false });
    }
    let result = collection
        .update_one(
            filter,
            doc! {
                "$set": {
                    "cover_image": &url,
                    "cover_key": &key,
                    "cover_alt": alt.trim(),
                    "updated_at": Utc::now().to_rfc3339(),
                }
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
        return Err(laravel::abort(404));
    }
    let cleanup_pending = if let Ok(old_key) = existing.get_str("cover_key") {
        media::delete_unreferenced_photo(old_key).await
    } else {
        false
    };
    Ok(json!({ "cover_image": url, "cover_alt": alt.trim(), "cleanup_pending": cleanup_pending }))
}

pub async fn remove_cover(guide_id: &str, slug: &str) -> laravel::Result<()> {
    let db = mongo::database().await?;
    let collection = db.collection::<Document>("destinations");
    let existing = collection
        .find_one(doc! { "slug": slug, "archived": { "$ne": true } })
        .await
        .map_err(db_error)?
        .ok_or_else(|| laravel::abort(404))?;
    if existing.get_str("submitted_by_guide_id").unwrap_or("") != guide_id
        || existing.get_bool("published").unwrap_or(false)
    {
        return Err(laravel::abort(403));
    }
    let key = existing.get_str("cover_key").ok().map(str::to_owned);
    let mut filter = doc! { "slug": slug, "submitted_by_guide_id": guide_id, "published": false };
    if let Some(key) = key.as_deref() {
        filter.insert("cover_key", key);
    }
    let result = collection
        .update_one(filter, doc! { "$unset": { "cover_image": "", "cover_key": "", "cover_alt": "" }, "$set": { "updated_at": Utc::now().to_rfc3339() } })
        .await
        .map_err(db_error)?;
    if result.matched_count == 0 {
        return Err(laravel::abort(404));
    }
    if let Some(key) = key {
        if let Err(error) = media::delete_photo(&key).await {
            let mut restore = doc! {
                "cover_image": existing.get_str("cover_image").unwrap_or(""),
                "cover_alt": existing.get_str("cover_alt").unwrap_or(""),
            };
            restore.insert("cover_key", &key);
            collection
                .update_one(
                    doc! { "slug": slug, "submitted_by_guide_id": guide_id, "published": false },
                    doc! { "$set": restore },
                )
                .await
                .map_err(db_error)?;
            return Err(error);
        }
    }
    Ok(())
}

fn db_error(error: mongodb::error::Error) -> laravel::Error {
    tracing::error!(%error, "Guide destination operation failed");
    laravel::abort(503)
}

#[cfg(test)]
mod tests {
    use super::{normalize_location, normalize_place_name};

    #[test]
    fn normalizes_place_names_and_barangay_locations_for_duplicate_detection() {
        assert_eq!(normalize_place_name("Mt. Kulago"), normalize_place_name("Mount Kulago"));
        assert_eq!(
            normalize_place_name("Impasug-ong Communal Ranch"),
            normalize_place_name("Communal Ranch")
        );
        assert_eq!(
            normalize_location("Brgy. Capitan Bayong, Impasug-ong"),
            normalize_location("Barangay Capitan Bayong, Impasugong, Bukidnon")
        );
    }
}
