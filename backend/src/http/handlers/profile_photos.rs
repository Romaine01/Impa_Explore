use laravel::auth::{Authenticated, MustVerifyEmail};
use laravel::http::UploadedFile;
use laravel::prelude::*;
use mongodb::bson::{Document, doc};
use serde_json::{Value, json};

use crate::services::{
    accounts::{Account, Role},
    media, mongo,
};

#[laravel::input]
#[validate(authenticated)]
pub struct ProfilePhotoUpload {
    #[validate(required, image, mimes("jpeg", "png", "webp"), max_kilobytes(5120))]
    photo: UploadedFile,
}

fn photo_role(account: &Account) -> laravel::Result<()> {
    if !matches!(account.role, Role::Tourist | Role::Guide) || !account.has_verified_email() {
        return Err(laravel::abort(403));
    }
    Ok(())
}

fn role_value(role: Role) -> &'static str {
    match role {
        Role::Tourist => "tourist",
        Role::Guide => "guide",
        Role::Admin => "admin",
    }
}

pub async fn show(Authenticated(account): Authenticated<Account>) -> laravel::Result<Json<Value>> {
    photo_role(&account)?;
    let db = mongo::database().await?;
    let mut url = db
        .collection::<Document>("users")
        .find_one(doc! { "id": &account.id })
        .await
        .map_err(db_error)?
        .and_then(|record| record.get_str("profile_image_url").ok().map(str::to_owned));

    if account.role == Role::Guide {
        if let Some(profile_url) = db
            .collection::<Document>("guide_profiles")
            .find_one(doc! { "user_id": &account.id })
            .await
            .map_err(db_error)?
            .and_then(|profile| profile.get_str("image_url").ok().map(str::to_owned))
        {
            url = Some(profile_url);
        }
    }

    Ok(Json(json!({ "url": url })))
}

pub async fn upload(
    Authenticated(account): Authenticated<Account>,
    Valid(form): Valid<ProfilePhotoUpload>,
) -> laravel::Result<Json<Value>> {
    photo_role(&account)?;
    let db = mongo::database().await?;
    let users = db.collection::<Document>("users");
    let Some(existing) = users
        .find_one(doc! { "id": &account.id, "role": role_value(account.role), "status": "active" })
        .await
        .map_err(db_error)?
    else {
        return Err(laravel::abort(404));
    };
    let old_url = existing.get_str("profile_image_url").ok().map(str::to_owned);
    let old_key = existing.get_str("profile_image_key").ok().map(str::to_owned);
    let profiles = db.collection::<Document>("guide_profiles");
    let previous_profile = if account.role == Role::Guide {
        Some(
            profiles
                .find_one(doc! { "user_id": &account.id })
                .await
                .map_err(db_error)?
                .ok_or_else(|| laravel::abort(404))?,
        )
    } else {
        None
    };

    let (new_key, new_url) = media::store_photo(form.photo, "profiles", &account.id, "profile").await?;
    let result = users
        .update_one(
            doc! { "id": &account.id, "role": role_value(account.role), "status": "active" },
            doc! { "$set": { "profile_image_url": &new_url, "profile_image_key": &new_key } },
        )
        .await;
    let result = match result {
        Ok(result) => result,
        Err(error) => {
            restore_user_photo(&users, &account.id, old_url.as_deref(), old_key.as_deref()).await;
            cleanup_upload(&new_key).await;
            return Err(db_error(error));
        }
    };
    if result.matched_count == 0 {
        cleanup_upload(&new_key).await;
        return Err(laravel::abort(404));
    }

    if account.role == Role::Guide {
        let guide_result = profiles
            .update_one(
                doc! { "user_id": &account.id },
                doc! { "$set": { "image_url": &new_url, "published": false, "approved": false, "updated_at": laravel::now().to_string() } },
            )
            .await;
        match guide_result {
            Ok(result) if result.matched_count > 0 => {}
            Ok(_) => {
                restore_user_photo(&users, &account.id, old_url.as_deref(), old_key.as_deref()).await;
                if let Some(previous) = previous_profile.as_ref() {
                    restore_guide_profile(&profiles, &account.id, previous).await;
                }
                cleanup_upload(&new_key).await;
                return Err(laravel::abort(404));
            }
            Err(error) => {
                restore_user_photo(&users, &account.id, old_url.as_deref(), old_key.as_deref()).await;
                if let Some(previous) = previous_profile.as_ref() {
                    restore_guide_profile(&profiles, &account.id, previous).await;
                }
                cleanup_upload(&new_key).await;
                return Err(db_error(error));
            }
        }
    }

    let cleanup_pending = if let Some(old_key) = old_key.filter(|key| key != &new_key) {
        media::delete_unreferenced_photo(&old_key).await
    } else {
        false
    };

    Ok(Json(json!({ "url": new_url, "cleanup_pending": cleanup_pending })))
}

pub async fn destroy(Authenticated(account): Authenticated<Account>) -> laravel::Result<Json<Value>> {
    photo_role(&account)?;
    let db = mongo::database().await?;
    let users = db.collection::<Document>("users");
    let Some(existing) = users
        .find_one(doc! { "id": &account.id, "role": role_value(account.role), "status": "active" })
        .await
        .map_err(db_error)?
    else {
        return Err(laravel::abort(404));
    };
    let old_url = existing.get_str("profile_image_url").ok().map(str::to_owned);
    let old_key = existing.get_str("profile_image_key").ok().map(str::to_owned);
    if old_url.is_none() && old_key.is_none() {
        return Ok(Json(json!({ "deleted": true })));
    }

    let profiles = db.collection::<Document>("guide_profiles");
    let previous_profile = if account.role == Role::Guide {
        profiles
            .find_one(doc! { "user_id": &account.id })
            .await
            .map_err(db_error)?
    } else {
        None
    };
    let result = users
        .update_one(
            doc! { "id": &account.id, "role": role_value(account.role), "status": "active" },
            doc! { "$unset": { "profile_image_url": "", "profile_image_key": "" } },
        )
        .await;
    let result = match result {
        Ok(result) => result,
        Err(error) => {
            restore_user_photo(&users, &account.id, old_url.as_deref(), old_key.as_deref()).await;
            return Err(db_error(error));
        }
    };
    if result.matched_count == 0 {
        return Err(laravel::abort(404));
    }

    if account.role == Role::Guide {
        if let Some(old_url) = old_url.as_deref() {
            if let Err(error) = profiles
                .update_one(
                    doc! { "user_id": &account.id, "image_url": old_url },
                    doc! { "$unset": { "image_url": "" }, "$set": { "published": false, "approved": false, "updated_at": laravel::now().to_string() } },
                )
                .await
            {
                restore_user_photo(&users, &account.id, Some(old_url), old_key.as_deref()).await;
                if let Some(previous) = previous_profile.as_ref() {
                    restore_guide_profile(&profiles, &account.id, previous).await;
                }
                return Err(db_error(error));
            }
        }
    }

    if let Some(old_key) = old_key {
        if let Err(error) = media::delete_photo(&old_key).await {
            restore_user_photo(&users, &account.id, old_url.as_deref(), Some(&old_key)).await;
            if let Some(previous) = previous_profile.as_ref() {
                restore_guide_profile(&profiles, &account.id, previous).await;
            }
            return Err(error);
        }
    }

    Ok(Json(json!({ "deleted": true })))
}

async fn restore_user_photo(
    users: &mongodb::Collection<Document>,
    user_id: &str,
    old_url: Option<&str>,
    old_key: Option<&str>,
) {
    let mut unset = doc! { "profile_image_url": "", "profile_image_key": "" };
    let mut set = Document::new();
    if let Some(url) = old_url {
        set.insert("profile_image_url", url);
        unset.remove("profile_image_url");
    }
    if let Some(key) = old_key {
        set.insert("profile_image_key", key);
        unset.remove("profile_image_key");
    }
    let mut update = Document::new();
    if !set.is_empty() {
        update.insert("$set", set);
    }
    if !unset.is_empty() {
        update.insert("$unset", unset);
    }
    if let Err(error) = users.update_one(doc! { "id": user_id }, update).await {
        tracing::error!(%error, user_id, "Could not restore profile photo record");
    }
}

async fn restore_guide_profile(profiles: &mongodb::Collection<Document>, guide_id: &str, previous: &Document) {
    let mut set = Document::new();
    let mut unset = Document::new();
    for field in ["image_url"] {
        if let Ok(value) = previous.get_str(field) {
            set.insert(field, value);
        } else {
            unset.insert(field, "");
        }
    }
    for field in ["published", "approved"] {
        if let Ok(value) = previous.get_bool(field) {
            set.insert(field, value);
        }
    }
    let mut update = Document::new();
    if !set.is_empty() {
        update.insert("$set", set);
    }
    if !unset.is_empty() {
        update.insert("$unset", unset);
    }
    if let Err(error) = profiles.update_one(doc! { "user_id": guide_id }, update).await {
        tracing::error!(%error, guide_id, "Could not restore guide profile photo");
    }
}

async fn cleanup_upload(key: &str) {
    media::delete_unreferenced_photo(key).await;
}

fn db_error(error: mongodb::error::Error) -> laravel::Error {
    tracing::error!(%error, "Profile photo operation failed");
    laravel::abort(503)
}
