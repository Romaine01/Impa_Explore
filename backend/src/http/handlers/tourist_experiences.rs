use laravel::auth::{Authenticated, MustVerifyEmail};
use laravel::http::UploadedFile;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::services::{
    accounts::{Account, Role},
    tourist_experiences::{self, TouristExperienceDraft},
};

#[laravel::query]
pub struct BrowseTouristExperiences {
    pub search: Option<String>,
    pub destination: Option<String>,
    #[default = false]
    pub mine: bool,
    #[default = 1]
    pub page: u32,
}

#[laravel::input]
#[validate(authenticated)]
pub struct TouristExperienceInput {
    #[validate(required, min_length(2), max_length(120))]
    destination_slug: String,
    #[validate(required, min_length(3), max_length(120))]
    title: String,
    #[validate(required, min_length(20), max_length(4000))]
    description: String,
    #[validate(required, min_length(10), max_length(10))]
    travel_date: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ExperiencePhotoUpload {
    #[validate(required, image, mimes("jpeg", "png", "webp"), max_kilobytes(5120))]
    photo: UploadedFile,
    #[validate(required, min_length(3), max_length(160))]
    alt: String,
}

fn tourist_only(account: &Account) -> laravel::Result<()> {
    if account.role != Role::Tourist || !account.has_verified_email() {
        return Err(laravel::abort(403));
    }
    Ok(())
}

pub async fn index(
    Authenticated(account): Authenticated<Account>,
    Query(query): Query<BrowseTouristExperiences>,
) -> laravel::Result<Json<Value>> {
    tourist_only(&account)?;
    if query.page == 0
        || query.page > 100
        || [&query.search, &query.destination]
            .iter()
            .any(|v| v.as_ref().is_some_and(|s| s.len() > 120))
    {
        return Err(laravel::abort(422));
    }
    let result = tourist_experiences::list_for_tourist(
        &account.id,
        query.search.as_deref(),
        query.destination.as_deref(),
        query.mine,
        query.page,
    )
    .await?;
    Ok(Json(result))
}

pub async fn show(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<String>,
) -> laravel::Result<Json<Value>> {
    tourist_only(&account)?;
    let post = tourist_experiences::get_for_tourist(&account.id, &id)
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    Ok(Json(json!({ "data": post })))
}

pub async fn store(
    Authenticated(account): Authenticated<Account>,
    Valid(form): Valid<TouristExperienceInput>,
) -> laravel::Result<Json<Value>> {
    tourist_only(&account)?;
    let created = tourist_experiences::create(
        &account.id,
        &account.name,
        TouristExperienceDraft {
            destination_slug: form.destination_slug,
            title: form.title,
            description: form.description,
            travel_date: form.travel_date,
        },
    )
    .await?;
    Ok(Json(
        json!({ "data": created, "message": "Travel experience published." }),
    ))
}

pub async fn update(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<String>,
    Valid(form): Valid<TouristExperienceInput>,
) -> laravel::Result<Json<Value>> {
    tourist_only(&account)?;
    let updated = tourist_experiences::update(
        &account.id,
        &id,
        TouristExperienceDraft {
            destination_slug: form.destination_slug,
            title: form.title,
            description: form.description,
            travel_date: form.travel_date,
        },
    )
    .await?;
    Ok(Json(
        json!({ "data": updated, "message": "Travel experience updated." }),
    ))
}

pub async fn destroy(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<String>,
) -> laravel::Result<Json<Value>> {
    tourist_only(&account)?;
    let cleanup_pending = tourist_experiences::delete(&account.id, &id).await?;
    Ok(Json(json!({ "deleted": true, "cleanup_pending": cleanup_pending })))
}

pub async fn upload_photo(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<String>,
    Valid(form): Valid<ExperiencePhotoUpload>,
) -> laravel::Result<Json<Value>> {
    tourist_only(&account)?;
    let photo = tourist_experiences::add_photo(&account.id, &id, form.photo, &form.alt).await?;
    Ok(Json(json!({ "photo": photo })))
}

pub async fn replace_photo(
    Authenticated(account): Authenticated<Account>,
    Params((id, photo_id)): Params<(String, String)>,
    Valid(form): Valid<ExperiencePhotoUpload>,
) -> laravel::Result<Json<Value>> {
    tourist_only(&account)?;
    let photo = tourist_experiences::replace_photo(&account.id, &id, &photo_id, form.photo, &form.alt).await?;
    Ok(Json(json!({ "photo": photo })))
}

pub async fn destroy_photo(
    Authenticated(account): Authenticated<Account>,
    Params((id, photo_id)): Params<(String, String)>,
) -> laravel::Result<Json<Value>> {
    tourist_only(&account)?;
    tourist_experiences::remove_photo(&account.id, &id, &photo_id).await?;
    Ok(Json(json!({ "deleted": true })))
}
