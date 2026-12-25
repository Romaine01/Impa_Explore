use laravel::auth::{Authenticated, MustVerifyEmail};
use laravel::http::UploadedFile;
use laravel::prelude::*;
use laravel::validation::invalid;
use mongodb::bson::{Document, doc};
use serde_json::{Value, json};

use crate::services::{
    accounts::{Account, Role},
    form_rules,
    guide_destinations::{normalize_location, normalize_place_name},
    media, mongo,
};

#[laravel::input]
#[validate(authenticated)]
pub struct ListingInput {
    #[validate(required, min_length(2), max_length(120))]
    title: String,
    #[validate(required, min_length(20), max_length(4000))]
    description: String,
    #[validate(required, max_length(160))]
    summary: String,
    #[validate(max_length(200))]
    location: Option<String>,
    #[validate(max_length(120))]
    category: Option<String>,
    #[validate(max_length(120))]
    destination_slug: Option<String>,
    #[validate(max_length(500))]
    activities: Option<String>,
    #[validate(max_length(500))]
    accessibility: Option<String>,
    #[validate(max_length(500))]
    transportation: Option<String>,
    #[validate(max_length(500))]
    safety_reminders: Option<String>,
    #[validate(max_length(500))]
    entrance_information: Option<String>,
    #[validate(max_length(50))]
    difficulty: Option<String>,
    #[validate(max_length(100))]
    estimated_duration: Option<String>,
    #[validate(max_length(20))]
    tour_type: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct PublicationInput {
    published: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub struct AvailabilityInput {
    closed: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub struct CoverUpload {
    #[validate(required, image, mimes("jpeg", "png", "webp"), max_kilobytes(5120))]
    photo: UploadedFile,
    #[validate(required, min_length(3), max_length(160))]
    alt: String,
}

async fn audit(actor: &str, action: &str, resource: &str) -> laravel::Result<()> {
    mongo::database().await?.collection::<Document>("audit_logs").insert_one(doc! { "actor_id": actor, "action": action, "resource": resource, "created_at": laravel::now().to_string() }).await.map_err(db_error)?;
    Ok(())
}

#[laravel::input]
#[validate(authenticated)]
pub struct GuideProfileInput {
    #[validate(required, min_length(2), max_length(100))]
    name: String,
    #[validate(required, min_length(20), max_length(4000))]
    biography: String,
    #[validate(max_length(500))]
    messenger_url: Option<String>,
    #[validate(max_length(500))]
    instagram_url: Option<String>,
    #[validate(max_length(500))]
    facebook_url: Option<String>,
    #[validate(max_length(500))]
    tiktok_url: Option<String>,
    #[validate(max_length(500))]
    youtube_url: Option<String>,
    #[validate(max_length(500))]
    specialties: Option<String>,
    #[validate(max_length(500))]
    destinations: Option<String>,
    #[validate(max_length(1000))]
    services: Option<String>,
    #[validate(max_length(500))]
    transportation: Option<String>,
    #[validate(max_length(1000))]
    inclusions: Option<String>,
    #[validate(max_length(1000))]
    exclusions: Option<String>,
    #[validate(max_length(20))]
    starting_price: Option<String>,
}

fn admin(account: &Account) -> laravel::Result<()> {
    if account.role != Role::Admin || !account.has_verified_email() {
        return Err(laravel::abort(403));
    }
    Ok(())
}

fn collection(kind: &str) -> laravel::Result<&'static str> {
    match kind {
        "destinations" => Ok("destinations"),
        "experiences" | "tourist-experiences" | "tourist_experiences" => Err(laravel::abort(403)),
        _ => Err(laravel::abort(404)),
    }
}

fn slug(title: &str) -> String {
    title
        .to_ascii_lowercase()
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

fn listing_fields(form: ListingInput) -> Document {
    let norm_name = normalize_place_name(&form.title);
    let loc = form.location.unwrap_or_default();
    let norm_loc = normalize_location(&loc);
    doc! {
        "title": form.title.trim(),
        "normalized_name": norm_name,
        "normalized_location": norm_loc,
        "summary": form.summary.trim(),
        "description": form.description.trim(),
        "location": loc,
        "category": form.category.unwrap_or_default(),
        "destination_slug": form.destination_slug.unwrap_or_default(),
        "activities": form.activities.unwrap_or_default(),
        "accessibility": form.accessibility.unwrap_or_default(),
        "transportation": form.transportation.unwrap_or_default(),
        "safety_reminders": form.safety_reminders.unwrap_or_default(),
        "entrance_information": form.entrance_information.unwrap_or_default(),
        "difficulty": form.difficulty.unwrap_or_default(),
        "estimated_duration": form.estimated_duration.unwrap_or_default(),
        "tour_type": form.tour_type.unwrap_or_default(),
        "published": false,
        "updated_at": laravel::now().to_string()
    }
}

async fn validate_destination(kind: &str, slug: Option<&str>) -> laravel::Result<()> {
    if kind != "experiences" {
        return Ok(());
    }
    let slug = slug.unwrap_or("").trim();
    if slug.is_empty() {
        return Ok(());
    }
    if crate::services::public_catalog::detail("destinations", slug)
        .await?
        .is_none()
    {
        invalid!(destination_slug => "Choose a published destination.");
    }
    Ok(())
}

pub async fn index(
    Authenticated(account): Authenticated<Account>,
    Params(kind): Params<String>,
) -> laravel::Result<Json<Value>> {
    admin(&account)?;
    let mut cursor = mongo::database()
        .await?
        .collection::<Document>(collection(&kind)?)
        .find(doc! {})
        .sort(doc! { "title": 1 })
        .limit(100)
        .await
        .map_err(db_error)?;
    let mut data = Vec::new();
    while cursor.advance().await.map_err(db_error)? {
        let mut item = cursor.deserialize_current().map_err(db_error)?;
        item.remove("_id");
        data.push(item);
    }
    Ok(Json(json!({ "data": data })))
}

pub async fn store(
    Authenticated(account): Authenticated<Account>,
    Params(kind): Params<String>,
    Valid(form): Valid<ListingInput>,
) -> laravel::Result<Json<Value>> {
    admin(&account)?;
    let name = slug(&form.title);
    if name.is_empty() {
        invalid!(title => "Use a title with letters or numbers.");
    }
    validate_destination(&kind, form.destination_slug.as_deref()).await?;
    let db = mongo::database().await?;
    let records = db.collection::<Document>(collection(&kind)?);
    records
        .create_index(
            mongodb::IndexModel::builder()
                .keys(doc! { "slug": 1 })
                .options(mongodb::options::IndexOptions::builder().unique(true).build())
                .build(),
        )
        .await
        .map_err(db_error)?;
    let mut record = listing_fields(form);
    record.extend(doc! { "slug": &name, "published": false, "archived": false, "created_by": &account.id });
    records.insert_one(record).await.map_err(db_error)?;
    Ok(Json(json!({ "slug": name, "published": false })))
}

pub async fn update(
    Authenticated(account): Authenticated<Account>,
    Params((kind, slug)): Params<(String, String)>,
    Valid(form): Valid<ListingInput>,
) -> laravel::Result<Json<Value>> {
    admin(&account)?;
    validate_destination(&kind, form.destination_slug.as_deref()).await?;
    let result = mongo::database()
        .await?
        .collection::<Document>(collection(&kind)?)
        .update_one(
            doc! { "slug": &slug, "archived": { "$ne": true } },
            doc! { "$set": listing_fields(form) },
        )
        .await
        .map_err(db_error)?;
    if result.matched_count == 0 {
        return Err(laravel::abort(404));
    }
    Ok(Json(json!({ "slug": slug })))
}

pub async fn publish(
    Authenticated(account): Authenticated<Account>,
    Params((kind, slug)): Params<(String, String)>,
    Valid(form): Valid<PublicationInput>,
) -> laravel::Result<Json<Value>> {
    admin(&account)?;
    if kind == "experiences" && form.published {
        let record = mongo::database()
            .await?
            .collection::<Document>("experiences")
            .find_one(doc! { "slug": &slug, "archived": { "$ne": true } })
            .await
            .map_err(db_error)?
            .ok_or_else(|| laravel::abort(404))?;
        let destination = record.get_str("destination_slug").unwrap_or("");
        if destination.is_empty() {
            invalid!(destination_slug => "Choose a published destination before publishing.");
        }
        validate_destination(&kind, Some(destination)).await?;
    }
    let result = mongo::database()
        .await?
        .collection::<Document>(collection(&kind)?)
        .update_one(
            doc! { "slug": &slug, "archived": { "$ne": true } },
            doc! {
                "$set": {
                    "published": form.published,
                    "verification_status": if form.published { "verified" } else { "pending_review" },
                    "updated_at": laravel::now().to_string()
                }
            },
        )
        .await
        .map_err(db_error)?;
    if result.matched_count == 0 {
        return Err(laravel::abort(404));
    }
    audit(
        &account.id,
        if form.published { "publish" } else { "unpublish" },
        &format!("{kind}/{slug}"),
    )
    .await?;
    Ok(Json(json!({ "published": form.published })))
}

pub async fn archive(
    Authenticated(account): Authenticated<Account>,
    Params((kind, slug)): Params<(String, String)>,
) -> laravel::Result<Json<Value>> {
    admin(&account)?;
    let result = mongo::database()
        .await?
        .collection::<Document>(collection(&kind)?)
        .update_one(
            doc! { "slug": &slug },
            doc! { "$set": { "archived": true, "published": false, "updated_at": laravel::now().to_string() } },
        )
        .await
        .map_err(db_error)?;
    if result.matched_count == 0 {
        return Err(laravel::abort(404));
    }
    audit(&account.id, "archive", &format!("{kind}/{slug}")).await?;
    Ok(Json(json!({ "archived": true })))
}

pub async fn availability(
    Authenticated(account): Authenticated<Account>,
    Params(slug): Params<String>,
    Valid(form): Valid<AvailabilityInput>,
) -> laravel::Result<Json<Value>> {
    admin(&account)?;
    let result = mongo::database()
        .await?
        .collection::<Document>("destinations")
        .update_one(
            doc! { "slug": &slug },
            doc! { "$set": { "closed": form.closed, "updated_at": laravel::now().to_string() } },
        )
        .await
        .map_err(db_error)?;
    if result.matched_count == 0 {
        return Err(laravel::abort(404));
    }
    audit(
        &account.id,
        if form.closed { "close" } else { "reopen" },
        &format!("destinations/{slug}"),
    )
    .await?;
    Ok(Json(json!({ "closed": form.closed })))
}

pub async fn cover(
    Authenticated(account): Authenticated<Account>,
    Params((kind, slug)): Params<(String, String)>,
    Valid(form): Valid<CoverUpload>,
) -> laravel::Result<Json<Value>> {
    admin(&account)?;
    let db = mongo::database().await?;
    let records = db.collection::<Document>(collection(&kind)?);
    let Some(existing) = records
        .find_one(doc! { "slug": &slug, "archived": { "$ne": true } })
        .await
        .map_err(db_error)?
    else {
        return Err(laravel::abort(404));
    };
    let old_key = existing.get_str("cover_key").ok().map(str::to_owned);
    let (path, url) = media::store_photo(form.photo, &format!("marketplace-{kind}"), &account.id, &slug).await?;
    let mut filter = doc! { "slug": &slug, "archived": { "$ne": true } };
    if let Some(old_key) = old_key.as_deref() {
        filter.insert("cover_key", old_key);
    } else {
        filter.insert("cover_key", doc! { "$exists": false });
    }
    let result = records
        .update_one(
            filter,
            doc! { "$set": { "cover_image": &url, "cover_key": &path, "cover_alt": form.alt.trim(), "published": false, "updated_at": laravel::now().to_string() } },
        )
        .await;
    let result = match result {
        Ok(result) => result,
        Err(error) => {
            cleanup_photo(&path).await;
            return Err(db_error(error));
        }
    };
    if result.matched_count == 0 {
        cleanup_photo(&path).await;
        return Err(laravel::abort(404));
    }
    let cleanup_pending = if let Some(old_key) = old_key {
        media::delete_unreferenced_photo(&old_key).await
    } else {
        false
    };
    audit(&account.id, "update_cover", &format!("{kind}/{slug}")).await?;
    Ok(Json(json!({ "cover_image": url, "cleanup_pending": cleanup_pending })))
}

pub async fn remove_cover(
    Authenticated(account): Authenticated<Account>,
    Params((kind, slug)): Params<(String, String)>,
) -> laravel::Result<Json<Value>> {
    admin(&account)?;
    let db = mongo::database().await?;
    let records = db.collection::<Document>(collection(&kind)?);
    let Some(existing) = records
        .find_one(doc! { "slug": &slug, "archived": { "$ne": true } })
        .await
        .map_err(db_error)?
    else {
        return Err(laravel::abort(404));
    };
    let key = existing.get_str("cover_key").ok().map(str::to_owned);
    let mut filter = doc! { "slug": &slug, "archived": { "$ne": true } };
    if let Some(key) = key.as_deref() {
        filter.insert("cover_key", key);
    }
    let result = records
        .update_one(
            filter,
            doc! { "$unset": { "cover_image": "", "cover_key": "", "cover_alt": "" }, "$set": { "updated_at": laravel::now().to_string() } },
        )
        .await
        .map_err(db_error)?;
    if result.matched_count == 0 {
        return Err(laravel::abort(404));
    }
    if let Some(key) = key {
        if let Err(error) = media::delete_photo(&key).await {
            let mut set = Document::new();
            let mut unset = Document::new();
            for field in ["cover_image", "cover_alt"] {
                if let Ok(value) = existing.get_str(field) {
                    set.insert(field, value);
                } else {
                    unset.insert(field, "");
                }
            }
            set.insert("cover_key", &key);
            let mut rollback = Document::new();
            if !set.is_empty() {
                rollback.insert("$set", set);
            }
            if !unset.is_empty() {
                rollback.insert("$unset", unset);
            }
            records
                .update_one(doc! { "slug": &slug, "archived": { "$ne": true } }, rollback)
                .await
                .map_err(db_error)?;
            return Err(error);
        }
    }
    audit(&account.id, "remove_cover", &format!("{kind}/{slug}")).await?;
    Ok(Json(json!({ "deleted": true })))
}

async fn cleanup_photo(key: &str) {
    media::delete_unreferenced_photo(key).await;
}

pub async fn my_profile(Authenticated(account): Authenticated<Account>) -> laravel::Result<Json<Value>> {
    if account.role != Role::Guide || !account.has_verified_email() {
        return Err(laravel::abort(403));
    }
    let profile = mongo::database()
        .await?
        .collection::<Document>("guide_profiles")
        .find_one(doc! { "user_id": &account.id })
        .await
        .map_err(db_error)?;
    Ok(Json(
        json!({ "data": profile.map(|mut item| { item.remove("_id"); item.remove("user_id"); item }) }),
    ))
}

pub async fn save_profile(
    Authenticated(account): Authenticated<Account>,
    Valid(form): Valid<GuideProfileInput>,
) -> laravel::Result<Json<Value>> {
    if account.role != Role::Guide || !account.has_verified_email() {
        return Err(laravel::abort(403));
    }
    if !form_rules::valid_name(&form.name) {
        invalid!(name => "Enter a valid display name.");
    }
    for link in [
        &form.messenger_url,
        &form.instagram_url,
        &form.facebook_url,
        &form.tiktok_url,
        &form.youtube_url,
    ] {
        if let Some(value) = link {
            if !value.is_empty() && !form_rules::valid_https_url(value) {
                invalid!(messenger_url => "Use a valid HTTPS link.");
            }
        }
    }
    if form
        .messenger_url
        .as_ref()
        .is_some_and(|link| !link.is_empty() && !form_rules::valid_messenger_url(link))
    {
        invalid!(messenger_url => "Use an HTTPS Messenger or Facebook link.");
    }
    if form
        .starting_price
        .as_ref()
        .is_some_and(|price| !price.is_empty() && !form_rules::valid_price(price))
    {
        invalid!(starting_price => "Enter a valid nonnegative price.");
    }
    let db = mongo::database().await?;
    let collection = db.collection::<Document>("guide_profiles");
    collection
        .create_index(
            mongodb::IndexModel::builder()
                .keys(doc! { "user_id": 1 })
                .options(mongodb::options::IndexOptions::builder().unique(true).build())
                .build(),
        )
        .await
        .map_err(db_error)?;
    collection.update_one(doc! { "user_id": &account.id }, doc! { "$set": { "name": form.name.trim(), "biography": form.biography.trim(), "messenger_url": form.messenger_url.unwrap_or_default(), "instagram_url": form.instagram_url.unwrap_or_default(), "facebook_url": form.facebook_url.unwrap_or_default(), "tiktok_url": form.tiktok_url.unwrap_or_default(), "youtube_url": form.youtube_url.unwrap_or_default(), "specialties": form.specialties.unwrap_or_default(), "destinations": form.destinations.unwrap_or_default(), "services": form.services.unwrap_or_default(), "transportation": form.transportation.unwrap_or_default(), "inclusions": form.inclusions.unwrap_or_default(), "exclusions": form.exclusions.unwrap_or_default(), "starting_price": form.starting_price.unwrap_or_default(), "published": false, "approved": false, "updated_at": laravel::now().to_string() }, "$setOnInsert": { "user_id": &account.id, "slug": format!("guide-{}", account.id), "status": "active" } }).upsert(true).await.map_err(db_error)?;
    Ok(Json(json!({ "message": "Profile saved as a private draft." })))
}

pub async fn guide_profiles(Authenticated(account): Authenticated<Account>) -> laravel::Result<Json<Value>> {
    admin(&account)?;
    let mut cursor = mongo::database()
        .await?
        .collection::<Document>("guide_profiles")
        .find(doc! {})
        .sort(doc! { "name": 1 })
        .limit(100)
        .await
        .map_err(db_error)?;
    let mut data = Vec::new();
    while cursor.advance().await.map_err(db_error)? {
        let mut item = cursor.deserialize_current().map_err(db_error)?;
        item.remove("_id");
        item.remove("user_id");
        data.push(item);
    }
    Ok(Json(json!({ "data": data })))
}

pub async fn approve_guide(
    Authenticated(account): Authenticated<Account>,
    Params(slug): Params<String>,
    Valid(form): Valid<PublicationInput>,
) -> laravel::Result<Json<Value>> {
    admin(&account)?;
    let result = mongo::database().await?.collection::<Document>("guide_profiles").update_one(doc! { "slug": &slug, "status": "active" }, doc! { "$set": { "approved": form.published, "published": form.published, "updated_at": laravel::now().to_string() } }).await.map_err(db_error)?;
    if result.matched_count == 0 {
        return Err(laravel::abort(404));
    }
    audit(
        &account.id,
        if form.published {
            "approve_guide"
        } else {
            "unpublish_guide"
        },
        &format!("guide_profiles/{slug}"),
    )
    .await?;
    Ok(Json(json!({ "published": form.published })))
}

fn db_error(error: mongodb::error::Error) -> laravel::Error {
    tracing::error!(%error, "Marketplace operation failed");
    laravel::abort(503)
}
