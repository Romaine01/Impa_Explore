use mongodb::bson::{Document, doc};
use serde::{Deserialize, Serialize, de::DeserializeOwned};

use crate::services::mongo;

pub async fn ensure_tours_migrated(db: &mongodb::Database) -> laravel::Result<()> {
    let legacy = db.collection::<Document>("experiences");
    let tours = db.collection::<Document>("tours");
    let mut cursor = legacy
        .find(doc! { "slug": { "$exists": true, "$ne": "" }, "tourist_id": { "$exists": false } })
        .limit(200)
        .await
        .map_err(database_error)?;
    while cursor.advance().await.map_err(database_error)? {
        let mut item = cursor.deserialize_current().map_err(database_error)?;
        item.remove("_id");
        let slug = item.get_str("slug").unwrap_or("").to_owned();
        if slug.is_empty() {
            continue;
        }
        tours
            .update_one(doc! { "slug": &slug }, doc! { "$setOnInsert": item })
            .upsert(true)
            .await
            .map_err(database_error)?;
    }
    Ok(())
}

pub async fn browse(
    collection: &str,
    search: Option<&str>,
    destination: Option<&str>,
    specialty: Option<&str>,
    service: Option<&str>,
    page: u32,
) -> laravel::Result<(Vec<Document>, bool)> {
    let target = match collection {
        "destinations" => "destinations",
        "tours" => "tours",
        "guide_profiles" => "guide_profiles",
        _ => return Err(laravel::abort(404)),
    };
    let db = mongo::database().await?;
    if target == "tours" {
        ensure_tours_migrated(&db).await?;
    }
    let mut filter = if target == "guide_profiles" {
        doc! { "published": true, "approved": true, "status": "active" }
    } else {
        doc! { "published": true, "archived": { "$ne": true }, "closed": { "$ne": true } }
    };
    if target == "tours" {
        filter.insert("destination_slug", doc! { "$in": published_destination_slugs().await? });
    }
    if target == "guide_profiles" {
        for (field, value) in [
            ("destinations", destination),
            ("specialties", specialty),
            ("services", service),
        ] {
            if let Some(term) = value.filter(|term| !term.trim().is_empty()) {
                filter.insert(field, doc! { "$regex": escape_regex(term.trim()), "$options": "i" });
            }
        }
    }
    if let Some(search) = search.filter(|s| !s.trim().is_empty()) {
        let escaped = escape_regex(search.trim());
        filter.insert(
            "$or",
            mongodb::bson::Bson::Array(vec![
                doc! { "title": { "$regex": &escaped, "$options": "i" } }.into(),
                doc! { "name": { "$regex": &escaped, "$options": "i" } }.into(),
                doc! { "summary": { "$regex": &escaped, "$options": "i" } }.into(),
                doc! { "biography": { "$regex": &escaped, "$options": "i" } }.into(),
                doc! { "category": { "$regex": &escaped, "$options": "i" } }.into(),
                doc! { "specialties": { "$regex": &escaped, "$options": "i" } }.into(),
            ]),
        );
    }
    let mut cursor = db
        .collection::<Document>(target)
        .find(filter)
        .sort(doc! { "slug": 1 })
        .skip(((page - 1) as u64) * 12)
        .limit(13)
        .await
        .map_err(database_error)?;
    let mut data = Vec::new();
    while cursor.advance().await.map_err(database_error)? {
        let item = cursor.deserialize_current().map_err(database_error)?;
        data.push(public_fields(item));
    }
    let has_more = data.len() > 12;
    data.truncate(12);
    Ok((data, has_more))
}

fn escape_regex(value: &str) -> String {
    value
        .chars()
        .flat_map(|c| {
            if "\\.*+?^${}()|[]".contains(c) {
                vec!['\\', c]
            } else {
                vec![c]
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::escape_regex;
    #[test]
    fn directory_filters_treat_regex_metacharacters_as_literal_text() {
        assert_eq!(escape_regex("ridge.*"), "ridge\\.\\*");
        assert_eq!(escape_regex("[guide]"), "\\[guide\\]");
    }
}

fn public_fields(item: Document) -> Document {
    let mut public = Document::new();
    for field in [
        "slug",
        "title",
        "name",
        "summary",
        "description",
        "biography",
        "cover_image",
        "cover_alt",
        "image_url",
        "category",
        "specialties",
        "destinations",
        "services",
        "starting_price",
        "activities",
        "messenger_url",
        "instagram_url",
        "facebook_url",
        "tiktok_url",
        "youtube_url",
        "location",
        "accessibility",
        "safety_reminders",
        "entrance_information",
        "difficulty",
        "estimated_duration",
        "transportation",
        "experience_slug",
        "destination_slug",
        "tour_type",
        "duration_type",
        "meeting_point",
        "instructions",
        "inclusions",
        "exclusions",
        "last_verified_date",
        "source_references",
    ] {
        if let Some(value) = item.get(field) {
            public.insert(field, value.clone());
        }
    }
    public
}

pub async fn tours_for_destination(slug: &str) -> laravel::Result<Vec<Document>> {
    let db = mongo::database().await?;
    ensure_tours_migrated(&db).await?;
    related(
        "tours",
        doc! { "destination_slug": slug, "published": true, "archived": { "$ne": true }, "closed": { "$ne": true } },
    )
    .await
}

pub async fn guides_for_tour(slug: &str) -> laravel::Result<Vec<Document>> {
    let mut cursor = mongo::database()
        .await?
        .collection::<Document>("itineraries")
        .find(doc! { "experience_slug": slug, "published": true })
        .limit(100)
        .await
        .map_err(database_error)?;
    let mut ids = std::collections::BTreeSet::new();
    while cursor.advance().await.map_err(database_error)? {
        let item = cursor.deserialize_current().map_err(database_error)?;
        if let Ok(id) = item.get_str("guide_id") {
            ids.insert(id.to_owned());
        }
    }
    related(
        "guide_profiles",
        doc! { "user_id": { "$in": ids.into_iter().collect::<Vec<_>>() }, "published": true, "approved": true, "status": "active" },
    )
    .await
}

pub async fn tours_for_guide(guide_id: &str) -> laravel::Result<Vec<Document>> {
    let db = mongo::database().await?;
    ensure_tours_migrated(&db).await?;
    let mut cursor = db
        .collection::<Document>("itineraries")
        .find(doc! { "guide_id": guide_id, "published": true })
        .limit(100)
        .await
        .map_err(database_error)?;
    let mut slugs = std::collections::BTreeSet::new();
    while cursor.advance().await.map_err(database_error)? {
        let item = cursor.deserialize_current().map_err(database_error)?;
        if let Ok(slug) = item.get_str("experience_slug") {
            slugs.insert(slug.to_owned());
        }
    }
    related(
        "tours",
        doc! { "slug": { "$in": slugs.into_iter().collect::<Vec<_>>() }, "destination_slug": { "$in": published_destination_slugs().await? }, "published": true, "archived": { "$ne": true }, "closed": { "$ne": true } },
    )
    .await
}

async fn related(collection: &str, filter: Document) -> laravel::Result<Vec<Document>> {
    let mut cursor = mongo::database()
        .await?
        .collection::<Document>(collection)
        .find(filter)
        .sort(doc! { "slug": 1 })
        .limit(30)
        .await
        .map_err(database_error)?;
    let mut items = Vec::new();
    while cursor.advance().await.map_err(database_error)? {
        items.push(public_fields(cursor.deserialize_current().map_err(database_error)?));
    }
    Ok(items)
}

pub async fn detail(collection: &str, slug: &str) -> laravel::Result<Option<Document>> {
    let target = match collection {
        "destinations" => "destinations",
        "tours" | "experiences" => "tours",
        "guide_profiles" => "guide_profiles",
        _ => return Ok(None),
    };
    if slug.is_empty()
        || slug.len() > 120
        || !slug
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
    {
        return Ok(None);
    }
    let db = mongo::database().await?;
    if target == "tours" {
        ensure_tours_migrated(&db).await?;
    }
    let filter = if target == "guide_profiles" {
        doc! { "slug": slug, "published": true, "status": "active", "approved": true }
    } else {
        doc! { "slug": slug, "published": true, "archived": { "$ne": true }, "closed": { "$ne": true } }
    };
    let found = db
        .collection::<Document>(target)
        .find_one(filter)
        .await
        .map_err(database_error)?;
    if target == "tours"
        && let Some(ref item) = found
    {
        let destination = item.get_str("destination_slug").unwrap_or("");
        if destination.is_empty()
            || db
                .collection::<Document>("destinations")
                .find_one(doc! { "slug": destination, "published": true, "archived": { "$ne": true }, "closed": { "$ne": true } })
                .await
                .map_err(database_error)?
                .is_none()
        {
            return Ok(None);
        }
    }
    Ok(found.map(public_fields))
}

async fn published_destination_slugs() -> laravel::Result<Vec<String>> {
    let mut cursor = mongo::database()
        .await?
        .collection::<Document>("destinations")
        .find(doc! { "published": true, "archived": { "$ne": true }, "closed": { "$ne": true } })
        .await
        .map_err(database_error)?;
    let mut slugs = Vec::new();
    while cursor.advance().await.map_err(database_error)? {
        let item = cursor.deserialize_current().map_err(database_error)?;
        if let Ok(slug) = item.get_str("slug") {
            slugs.push(slug.to_owned());
        }
    }
    Ok(slugs)
}

#[derive(Deserialize, Serialize)]
pub struct TourSummary {
    pub slug: String,
    pub title: String,
    pub summary: String,
}

#[derive(Deserialize, Serialize)]
pub struct GuideSummary {
    pub slug: String,
    pub name: String,
    pub biography: String,
}

#[derive(Deserialize, Serialize)]
pub struct ReviewSummary {
    pub rating: u8,
    pub comment: String,
    pub experience_slug: String,
}

#[derive(Deserialize, Serialize)]
pub struct ItinerarySummary {
    pub slug: String,
    pub title: String,
    pub summary: String,
    #[serde(default)]
    pub experience_slug: String,
}

pub async fn tours() -> laravel::Result<Vec<TourSummary>> {
    let db = mongo::database().await?;
    ensure_tours_migrated(&db).await?;
    list(
        "tours",
        doc! { "published": true, "archived": { "$ne": true }, "closed": { "$ne": true }, "destination_slug": { "$in": published_destination_slugs().await? } },
        doc! { "title": 1 },
    )
    .await
}

pub async fn guides() -> laravel::Result<Vec<GuideSummary>> {
    list(
        "guide_profiles",
        doc! { "published": true, "status": "active", "approved": true },
        doc! { "name": 1 },
    )
    .await
}

pub async fn reviews() -> laravel::Result<Vec<ReviewSummary>> {
    list(
        "reviews",
        doc! { "status": "published", "booking_status": "completed", "verified_booking": true },
        doc! { "created_at": -1 },
    )
    .await
}

pub async fn verified_reviews_for(guide_id: &str) -> laravel::Result<Vec<Document>> {
    let mut cursor = mongo::database()
        .await?
        .collection::<Document>("reviews")
        .find(doc! { "guide_id": guide_id, "status": "published", "booking_status": "completed", "verified_booking": true })
        .sort(doc! { "created_at": -1 })
        .limit(20)
        .await
        .map_err(database_error)?;
    let mut reviews = Vec::new();
    while cursor.advance().await.map_err(database_error)? {
        let item = cursor.deserialize_current().map_err(database_error)?;
        let mut public = Document::new();
        if let Ok(id) = item.get_str("_id") {
            public.insert("id", id);
        }
        for field in [
            "rating",
            "comment",
            "experience_slug",
            "experience_title",
            "tourist_name",
        ] {
            if let Some(value) = item.get(field) {
                public.insert(field, value.clone());
            }
        }
        if let Ok(created) = item.get_datetime("created_at") {
            public.insert("created_at", created.to_string());
        }
        public.insert("edited", item.get_i32("edit_count").unwrap_or(0) > 0);
        reviews.push(public);
    }
    Ok(reviews)
}

pub async fn itineraries() -> laravel::Result<Vec<ItinerarySummary>> {
    let db = mongo::database().await?;
    ensure_tours_migrated(&db).await?;
    let mut guides = db
        .collection::<Document>("guide_profiles")
        .find(doc! { "published": true, "approved": true, "status": "active" })
        .await
        .map_err(database_error)?;
    let mut ids = Vec::new();
    while guides.advance().await.map_err(database_error)? {
        let guide = guides.deserialize_current().map_err(database_error)?;
        if let Ok(id) = guide.get_str("user_id") {
            ids.push(id.to_owned());
        }
    }
    let mut tours_cursor = db
        .collection::<Document>("tours")
        .find(doc! { "published": true, "archived": { "$ne": true }, "closed": { "$ne": true }, "destination_slug": { "$in": published_destination_slugs().await? } })
        .await
        .map_err(database_error)?;
    let mut slugs = Vec::new();
    while tours_cursor.advance().await.map_err(database_error)? {
        let tour = tours_cursor.deserialize_current().map_err(database_error)?;
        if let Ok(slug) = tour.get_str("slug") {
            slugs.push(slug.to_owned());
        }
    }
    list(
        "itineraries",
        doc! { "published": true, "guide_id": { "$in": ids }, "experience_slug": { "$in": slugs } },
        doc! { "title": 1 },
    )
    .await
}

pub async fn published_itineraries_for(field: &str, value: &str) -> laravel::Result<Vec<Document>> {
    if !matches!(field, "guide_id" | "experience_slug") {
        return Err(laravel::abort(404));
    }
    let mut filter = doc! { "published": true };
    filter.insert(field, value);
    if field == "experience_slug" {
        let mut cursor = mongo::database()
            .await?
            .collection::<Document>("guide_profiles")
            .find(doc! { "published": true, "approved": true, "status": "active" })
            .await
            .map_err(database_error)?;
        let mut approved_ids = Vec::new();
        while cursor.advance().await.map_err(database_error)? {
            let guide = cursor.deserialize_current().map_err(database_error)?;
            if let Ok(id) = guide.get_str("user_id") {
                approved_ids.push(id.to_owned());
            }
        }
        filter.insert("guide_id", doc! { "$in": approved_ids });
    }
    let mut cursor = mongo::database()
        .await?
        .collection::<Document>("itineraries")
        .find(filter)
        .sort(doc! { "title": 1 })
        .limit(30)
        .await
        .map_err(database_error)?;
    let mut items = Vec::new();
    while cursor.advance().await.map_err(database_error)? {
        let item = cursor.deserialize_current().map_err(database_error)?;
        let tour_slug = item.get_str("experience_slug").unwrap_or("");
        if detail("tours", tour_slug).await?.is_some() {
            items.push(public_fields(item));
        }
    }
    Ok(items)
}

async fn list<T>(collection: &str, filter: Document, sort: Document) -> laravel::Result<Vec<T>>
where
    T: DeserializeOwned + Unpin + Send + Sync,
{
    let mut cursor = mongo::database()
        .await?
        .collection::<T>(collection)
        .find(filter)
        .sort(sort)
        .limit(20)
        .await
        .map_err(database_error)?;
    let mut items = Vec::new();
    while cursor.advance().await.map_err(database_error)? {
        items.push(cursor.deserialize_current().map_err(database_error)?);
    }
    Ok(items)
}

fn database_error(error: mongodb::error::Error) -> laravel::Error {
    tracing::error!(%error, "public catalog query failed");
    laravel::abort(503)
}
