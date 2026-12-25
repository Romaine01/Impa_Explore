use laravel::auth::{Authenticated, MustVerifyEmail};
use laravel::http::UploadedFile;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::services::{
    accounts::{Account, Role},
    guide_destinations::{self, GuideDestinationDraft},
};

#[laravel::input]
#[validate(authenticated)]
pub struct GuideDestinationInput {
    #[validate(required, min_length(3), max_length(120))]
    title: String,
    #[validate(max_length(160))]
    summary: Option<String>,
    #[validate(required, min_length(20), max_length(4000))]
    description: String,
    #[validate(required, min_length(3), max_length(200))]
    location: String,
    #[validate(required, min_length(2), max_length(120))]
    category: String,
    #[validate(max_length(500))]
    activities: Option<String>,
    #[validate(max_length(500))]
    accessibility: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct GuideDestinationPhotoUpload {
    #[validate(required, image, mimes("jpeg", "png", "webp"), max_kilobytes(5120))]
    photo: UploadedFile,
    #[validate(required, min_length(3), max_length(160))]
    alt: String,
}

fn approved_guide_only(account: &Account) -> laravel::Result<()> {
    if account.role != Role::Guide || !account.has_verified_email() {
        return Err(laravel::abort(403));
    }
    Ok(())
}

pub async fn index(Authenticated(account): Authenticated<Account>) -> laravel::Result<Json<Value>> {
    approved_guide_only(&account)?;
    let data = guide_destinations::list_for_guide(&account.id).await?;
    Ok(Json(data))
}

pub async fn store(
    Authenticated(account): Authenticated<Account>,
    Valid(form): Valid<GuideDestinationInput>,
) -> laravel::Result<Json<Value>> {
    approved_guide_only(&account)?;
    let created = guide_destinations::submit(
        &account.id,
        &account.name,
        GuideDestinationDraft {
            title: form.title,
            summary: form.summary,
            description: form.description,
            location: form.location,
            category: form.category,
            activities: form.activities,
            accessibility: form.accessibility,
        },
    )
    .await?;
    Ok(Json(json!({
        "data": created,
        "message": "Destination submitted for platform verification before public publication.",
    })))
}

pub async fn update(
    Authenticated(account): Authenticated<Account>,
    Params(slug): Params<String>,
    Valid(form): Valid<GuideDestinationInput>,
) -> laravel::Result<Json<Value>> {
    approved_guide_only(&account)?;
    let updated = guide_destinations::update_pending(
        &account.id,
        &slug,
        GuideDestinationDraft {
            title: form.title,
            summary: form.summary,
            description: form.description,
            location: form.location,
            category: form.category,
            activities: form.activities,
            accessibility: form.accessibility,
        },
    )
    .await?;
    Ok(Json(
        json!({ "data": updated, "message": "Pending destination submission updated." }),
    ))
}

pub async fn destroy(
    Authenticated(account): Authenticated<Account>,
    Params(slug): Params<String>,
) -> laravel::Result<Json<Value>> {
    approved_guide_only(&account)?;
    guide_destinations::withdraw(&account.id, &slug).await?;
    Ok(Json(json!({ "deleted": true })))
}

pub async fn upload_photo(
    Authenticated(account): Authenticated<Account>,
    Params(slug): Params<String>,
    Valid(form): Valid<GuideDestinationPhotoUpload>,
) -> laravel::Result<Json<Value>> {
    approved_guide_only(&account)?;
    let uploaded = guide_destinations::upload_cover(&account.id, &slug, form.photo, &form.alt).await?;
    Ok(Json(uploaded))
}

pub async fn remove_photo(
    Authenticated(account): Authenticated<Account>,
    Params(slug): Params<String>,
) -> laravel::Result<Json<Value>> {
    approved_guide_only(&account)?;
    guide_destinations::remove_cover(&account.id, &slug).await?;
    Ok(Json(json!({ "deleted": true })))
}
