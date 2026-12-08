use laravel::auth::{Authenticated, MustVerifyEmail};
use laravel::prelude::*;
use serde_json::Value;

use crate::services::{
    accounts::{Account, Role},
    reviews,
};

fn require_tourist(account: &Account) -> laravel::Result<()> {
    if account.role != Role::Tourist || !account.has_verified_email() {
        return Err(laravel::abort(403));
    }
    Ok(())
}

#[laravel::input]
#[validate(authenticated)]
pub struct CreateReviewInput {
    booking_id: String,
    rating: i32,
    comment: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateReviewInput {
    rating: i32,
    comment: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ReportReviewInput {
    reason: String,
}

pub async fn tourist_index(Authenticated(account): Authenticated<Account>) -> laravel::Result<Json<Value>> {
    require_tourist(&account)?;
    Ok(Json(reviews::list_tourist_reviews_and_eligible(&account.id).await?))
}

pub async fn store(
    Authenticated(account): Authenticated<Account>,
    Valid(form): Valid<CreateReviewInput>,
) -> laravel::Result<Json<Value>> {
    require_tourist(&account)?;
    Ok(Json(
        reviews::submit_review(&account.id, &account.name, &form.booking_id, form.rating, &form.comment).await?,
    ))
}

pub async fn update(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<String>,
    Valid(form): Valid<UpdateReviewInput>,
) -> laravel::Result<Json<Value>> {
    require_tourist(&account)?;
    Ok(Json(
        reviews::update_review(&account.id, &id, form.rating, &form.comment).await?,
    ))
}

pub async fn report(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<String>,
    Valid(form): Valid<ReportReviewInput>,
) -> laravel::Result<Json<Value>> {
    if !account.has_verified_email() {
        return Err(laravel::abort(403));
    }
    Ok(Json(
        reviews::report_review(&account.id, &account.name, &id, &form.reason).await?,
    ))
}
