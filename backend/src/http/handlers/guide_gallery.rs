use laravel::auth::{Authenticated, MustVerifyEmail};
use laravel::http::UploadedFile;
use laravel::prelude::*;
use laravel::storage;
use laravel::validation::invalid;
use mongodb::bson::{Document, doc};
use serde_json::{Value, json};

use crate::services::{
    accounts::{Account, Role},
    mongo,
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
    let mut cursor = mongo::database()
        .await?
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
    Ok(Json(json!({ "data": data })))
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
    let path = form
        .photo
        .store(format!("guides/{}/{id}", account.id))
        .disk("s3")
        .await?;
    let url = storage::disk("s3")?.url(&path).await?;
    collection.insert_one(doc! { "id": &id, "guide_id": &account.id, "key": &path, "url": &url, "alt": form.alt.trim(), "created_at": laravel::now().to_string() }).await.map_err(db_error)?;
    db.collection::<Document>("guide_profiles")
        .update_one(
            doc! { "user_id": &account.id },
            doc! { "$set": { "published": false, "approved": false } },
        )
        .await
        .map_err(db_error)?;
    Ok(Json(json!({ "id": id, "url": url, "alt": form.alt })))
}

pub async fn destroy(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<String>,
) -> laravel::Result<Json<Value>> {
    guide(&account)?;
    let collection = mongo::database().await?.collection::<Document>("guide_gallery");
    let photo = collection
        .find_one(doc! { "id": &id, "guide_id": &account.id })
        .await
        .map_err(db_error)?
        .ok_or_else(|| laravel::abort(404))?;
    let key = photo.get_str("key").map_err(|_| laravel::abort(503))?;
    storage::disk("s3")?.delete(key).await?;
    collection
        .delete_one(doc! { "id": &id, "guide_id": &account.id })
        .await
        .map_err(db_error)?;
    if let Ok(url) = photo.get_str("url") {
        mongo::database()
            .await?
            .collection::<Document>("guide_profiles")
            .update_one(
                doc! { "user_id": &account.id, "image_url": url },
                doc! { "$unset": { "image_url": "" }, "$set": { "published": false, "approved": false } },
            )
            .await
            .map_err(db_error)?;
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
    let url = photo.get_str("url").map_err(|_| laravel::abort(503))?;
    let result = db.collection::<Document>("guide_profiles").update_one(doc! { "user_id": &account.id }, doc! { "$set": { "image_url": url, "published": false, "approved": false, "updated_at": laravel::now().to_string() } }).await.map_err(db_error)?;
    if result.matched_count == 0 {
        return Err(laravel::abort(404));
    }
    Ok(Json(json!({ "image_url": url })))
}

fn db_error(error: mongodb::error::Error) -> laravel::Error {
    tracing::error!(%error, "Guide gallery operation failed");
    laravel::abort(503)
}
