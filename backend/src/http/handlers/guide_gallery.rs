use laravel::auth::{Authenticated, MustVerifyEmail};
use laravel::http::UploadedFile;
use laravel::prelude::*;
use laravel::validation::invalid;
use mongodb::bson::{Document, doc};
use serde_json::{Value, json};

use crate::services::{
    accounts::{Account, Role},
    media, mongo,
};

#[laravel::input]
#[validate(authenticated)]
pub struct PhotoUpload {
    #[validate(required, image, mimes("jpeg", "png", "webp"), max_kilobytes(5120))]
    photo: UploadedFile,
    #[validate(required, min_length(3), max_length(160))]
    alt: String,
}

fn guide(account: &Account) -> laravel::Result<()> {
    if account.role != Role::Guide || !account.has_verified_email() {
        return Err(laravel::abort(403));
    }
    Ok(())
}

pub async fn index(Authenticated(account): Authenticated<Account>) -> laravel::Result<Json<Value>> {
    guide(&account)?;
    let db = mongo::database().await?;
    let mut cursor = db
        .collection::<Document>("guide_gallery")
        .find(doc! { "guide_id": &account.id })
        .sort(doc! { "created_at": 1 })
        .limit(20)
        .await
        .map_err(db_error)?;
    let mut data = Vec::new();
    while cursor.advance().await.map_err(db_error)? {
        let mut photo = cursor.deserialize_current().map_err(db_error)?;
        photo.remove("_id");
        photo.remove("guide_id");
        photo.remove("key");
        data.push(photo);
    }
    let profile_image_url = db
        .collection::<Document>("guide_profiles")
        .find_one(doc! { "user_id": &account.id })
        .await
        .map_err(db_error)?
        .and_then(|profile| profile.get_str("image_url").ok().map(str::to_owned));
    Ok(Json(json!({ "data": data, "profile_image_url": profile_image_url })))
}

pub async fn store(
    Authenticated(account): Authenticated<Account>,
    Valid(form): Valid<PhotoUpload>,
) -> laravel::Result<Json<Value>> {
    guide(&account)?;
    let db = mongo::database().await?;
    let collection = db.collection::<Document>("guide_gallery");
    let limit = std::env::var("GUIDE_GALLERY_LIMIT")
        .ok()
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(20)
        .min(20);
    if collection
        .count_documents(doc! { "guide_id": &account.id })
        .await
        .map_err(db_error)?
        >= limit
    {
        invalid!(photo => "Your gallery is full. Remove a photo before adding another.");
    }
    let id = mongodb::bson::oid::ObjectId::new().to_hex();
    let (key, url) = media::store_photo(form.photo, "guide-gallery", &account.id, &id).await?;
    if let Err(error) = collection
        .insert_one(doc! { "id": &id, "guide_id": &account.id, "key": &key, "url": &url, "alt": form.alt.trim(), "created_at": laravel::now().to_string() })
        .await
    {
        cleanup(&key).await;
        return Err(db_error(error));
    }
    if let Err(error) = db
        .collection::<Document>("guide_profiles")
        .update_one(
            doc! { "user_id": &account.id },
            doc! { "$set": { "published": false, "approved": false } },
        )
        .await
    {
        if let Err(cleanup_error) = collection.delete_one(doc! { "id": &id, "guide_id": &account.id }).await {
            tracing::error!(%cleanup_error, photo_id = %id, "Could not roll back failed gallery insert");
        }
        cleanup(&key).await;
        return Err(db_error(error));
    }
    Ok(Json(json!({ "id": id, "url": url, "alt": form.alt })))
}

pub async fn replace(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<String>,
    Valid(form): Valid<PhotoUpload>,
) -> laravel::Result<Json<Value>> {
    guide(&account)?;
    let db = mongo::database().await?;
    let collection = db.collection::<Document>("guide_gallery");
    let photo = collection
        .find_one(doc! { "id": &id, "guide_id": &account.id })
        .await
        .map_err(db_error)?
        .ok_or_else(|| laravel::abort(404))?;
    let old_key = photo.get_str("key").map_err(|_| laravel::abort(503))?.to_owned();
    let old_url = photo.get_str("url").map_err(|_| laravel::abort(503))?.to_owned();
    let profiles = db.collection::<Document>("guide_profiles");
    let previous_profile = profiles
        .find_one(doc! { "user_id": &account.id })
        .await
        .map_err(db_error)?;
    let users = db.collection::<Document>("users");
    let previous_user = users.find_one(doc! { "id": &account.id }).await.map_err(db_error)?;
    let (new_key, new_url) = media::store_photo(form.photo, "guide-gallery", &account.id, &id).await?;

    let result = collection
        .update_one(
            doc! { "id": &id, "guide_id": &account.id, "key": &old_key },
            doc! { "$set": { "key": &new_key, "url": &new_url, "alt": form.alt.trim() } },
        )
        .await;
    let result = match result {
        Ok(result) => result,
        Err(error) => {
            cleanup(&new_key).await;
            return Err(db_error(error));
        }
    };
    if result.matched_count == 0 {
        cleanup(&new_key).await;
        return Err(laravel::abort(404));
    }

    let avatar_result = profiles
        .update_one(
            doc! { "user_id": &account.id, "image_url": &old_url },
            doc! { "$set": { "image_url": &new_url, "published": false, "approved": false, "updated_at": laravel::now().to_string() } },
        )
        .await;
    if let Err(error) = avatar_result {
        restore_gallery_photo(
            &collection,
            &account.id,
            &id,
            &old_key,
            &old_url,
            photo.get_str("alt").unwrap_or(""),
        )
        .await;
        if let Some(previous) = previous_profile.as_ref() {
            restore_guide_profile(&profiles, &account.id, previous).await;
        }
        cleanup(&new_key).await;
        return Err(db_error(error));
    }
    if let Err(error) = db
        .collection::<Document>("users")
        .update_one(
            doc! { "id": &account.id, "profile_image_url": &old_url },
            doc! { "$set": { "profile_image_url": &new_url }, "$unset": { "profile_image_key": "" } },
        )
        .await
    {
        restore_gallery_photo(
            &collection,
            &account.id,
            &id,
            &old_key,
            &old_url,
            photo.get_str("alt").unwrap_or(""),
        )
        .await;
        if let Some(previous) = previous_profile.as_ref() {
            restore_guide_profile(&profiles, &account.id, previous).await;
        }
        if let Some(previous) = previous_user.as_ref() {
            restore_user_record(&users, &account.id, previous).await;
        }
        cleanup(&new_key).await;
        return Err(db_error(error));
    }

    let cleanup_pending = media::delete_unreferenced_photo(&old_key).await;
    Ok(Json(json!({
        "photo": { "id": id, "url": new_url, "alt": form.alt.trim() },
        "cleanup_pending": cleanup_pending
    })))
}

pub async fn destroy(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<String>,
) -> laravel::Result<Json<Value>> {
    guide(&account)?;
    let db = mongo::database().await?;
    let collection = db.collection::<Document>("guide_gallery");
    let photo = collection
        .find_one(doc! { "id": &id, "guide_id": &account.id })
        .await
        .map_err(db_error)?
        .ok_or_else(|| laravel::abort(404))?;
    let key = photo.get_str("key").map_err(|_| laravel::abort(503))?;
    let url = photo.get_str("url").map_err(|_| laravel::abort(503))?.to_owned();
    let profiles = db.collection::<Document>("guide_profiles");
    let previous_profile = profiles
        .find_one(doc! { "user_id": &account.id })
        .await
        .map_err(db_error)?;
    let users = db.collection::<Document>("users");
    let previous_user = users.find_one(doc! { "id": &account.id }).await.map_err(db_error)?;
    let deleted = collection
        .delete_one(doc! { "id": &id, "guide_id": &account.id, "key": key })
        .await
        .map_err(db_error)?;
    if deleted.deleted_count == 0 {
        return Err(laravel::abort(404));
    }
    let profile_result = profiles
        .update_one(
            doc! { "user_id": &account.id, "image_url": &url },
            doc! { "$unset": { "image_url": "" }, "$set": { "published": false, "approved": false } },
        )
        .await;
    if let Err(error) = profile_result {
        restore_gallery_record(&collection, &photo).await;
        if let Some(previous) = previous_profile.as_ref() {
            restore_guide_profile(&profiles, &account.id, previous).await;
        }
        return Err(db_error(error));
    }
    let account_result = users
        .update_one(
            doc! { "id": &account.id, "profile_image_url": &url },
            doc! { "$unset": { "profile_image_url": "", "profile_image_key": "" } },
        )
        .await;
    if let Err(error) = account_result {
        restore_gallery_record(&collection, &photo).await;
        if let Some(previous) = previous_profile.as_ref() {
            restore_guide_profile(&profiles, &account.id, previous).await;
        }
        if let Some(previous) = previous_user.as_ref() {
            restore_user_record(&users, &account.id, previous).await;
        }
        return Err(db_error(error));
    }

    if let Err(error) = media::delete_photo(key).await {
        restore_gallery_record(&collection, &photo).await;
        if let Some(previous) = previous_profile.as_ref() {
            restore_guide_profile(&profiles, &account.id, previous).await;
        }
        if let Some(previous) = previous_user.as_ref() {
            restore_user_record(&users, &account.id, previous).await;
        }
        return Err(error);
    }
    Ok(Json(json!({ "deleted": true })))
}

pub async fn profile_picture(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<String>,
) -> laravel::Result<Json<Value>> {
    guide(&account)?;
    let db = mongo::database().await?;
    let photo = db
        .collection::<Document>("guide_gallery")
        .find_one(doc! { "id": &id, "guide_id": &account.id })
        .await
        .map_err(db_error)?
        .ok_or_else(|| laravel::abort(404))?;
    let url = photo.get_str("url").map_err(|_| laravel::abort(503))?.to_owned();
    let gallery_key = photo.get_str("key").map_err(|_| laravel::abort(503))?;
    let users = db.collection::<Document>("users");
    let old_user = users
        .find_one(doc! { "id": &account.id })
        .await
        .map_err(db_error)?
        .ok_or_else(|| laravel::abort(404))?;
    let old_key = old_user.get_str("profile_image_key").ok().map(str::to_owned);
    let profiles = db.collection::<Document>("guide_profiles");
    let profile = profiles
        .find_one(doc! { "user_id": &account.id })
        .await
        .map_err(db_error)?
        .ok_or_else(|| laravel::abort(404))?;
    let profile_result = profiles
        .update_one(
            doc! { "user_id": &account.id },
            doc! { "$set": { "image_url": &url, "published": false, "approved": false, "updated_at": laravel::now().to_string() } },
        )
        .await
        .map_err(db_error)?;
    if profile_result.matched_count == 0 {
        return Err(laravel::abort(404));
    }
    let user_result = users
        .update_one(
            doc! { "id": &account.id, "role": "guide" },
            doc! { "$set": { "profile_image_url": &url }, "$unset": { "profile_image_key": "" } },
        )
        .await;
    match user_result {
        Ok(result) if result.matched_count > 0 => {}
        Ok(_) => {
            restore_guide_profile(&profiles, &account.id, &profile).await;
            restore_user_record(&users, &account.id, &old_user).await;
            return Err(laravel::abort(404));
        }
        Err(error) => {
            restore_guide_profile(&profiles, &account.id, &profile).await;
            restore_user_record(&users, &account.id, &old_user).await;
            return Err(db_error(error));
        }
    }
    let cleanup_pending = if let Some(old_key) = old_key.filter(|key| key != gallery_key) {
        media::delete_unreferenced_photo(&old_key).await
    } else {
        false
    };
    Ok(Json(json!({ "image_url": url, "cleanup_pending": cleanup_pending })))
}

async fn restore_gallery_photo(
    collection: &mongodb::Collection<Document>,
    guide_id: &str,
    id: &str,
    key: &str,
    url: &str,
    alt: &str,
) {
    if let Err(error) = collection
        .update_one(
            doc! { "id": id, "guide_id": guide_id },
            doc! { "$set": { "key": key, "url": url, "alt": alt } },
        )
        .await
    {
        tracing::error!(%error, photo_id = id, "Could not restore replaced gallery photo");
    }
}

async fn restore_gallery_record(collection: &mongodb::Collection<Document>, photo: &Document) {
    if let Err(error) = collection.insert_one(photo.clone()).await {
        tracing::error!(%error, "Could not restore removed gallery photo record");
    }
}

async fn restore_user_record(users: &mongodb::Collection<Document>, user_id: &str, previous: &Document) {
    let mut set = Document::new();
    let mut unset = Document::new();
    for field in ["profile_image_url", "profile_image_key"] {
        if let Ok(value) = previous.get_str(field) {
            set.insert(field, value);
        } else {
            unset.insert(field, "");
        }
    }
    let mut change = Document::new();
    if !set.is_empty() {
        change.insert("$set", set);
    }
    if !unset.is_empty() {
        change.insert("$unset", unset);
    }
    if let Err(error) = users.update_one(doc! { "id": user_id }, change).await {
        tracing::error!(%error, user_id, "Could not restore user profile photo");
    }
}

async fn restore_guide_profile(profiles: &mongodb::Collection<Document>, guide_id: &str, previous: &Document) {
    let mut update = Document::new();
    let mut unset = Document::new();
    if let Ok(url) = previous.get_str("image_url") {
        update.insert("image_url", url);
    } else {
        unset.insert("image_url", "");
    }
    for field in ["published", "approved"] {
        if let Ok(value) = previous.get_bool(field) {
            update.insert(field, value);
        }
    }
    let mut change = Document::new();
    if !update.is_empty() {
        change.insert("$set", update);
    }
    if !unset.is_empty() {
        change.insert("$unset", unset);
    }
    if let Err(error) = profiles.update_one(doc! { "user_id": guide_id }, change).await {
        tracing::error!(%error, guide_id, "Could not restore guide profile photo");
    }
}

async fn cleanup(key: &str) {
    media::delete_unreferenced_photo(key).await;
}

fn db_error(error: mongodb::error::Error) -> laravel::Error {
    tracing::error!(%error, "Guide gallery operation failed");
    laravel::abort(503)
}
