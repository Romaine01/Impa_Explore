use laravel::auth::{Authenticated, MustVerifyEmail};
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::services::{
    accounts::{Account, Role},
    reports,
};

fn require(account: &Account, role: Role) -> laravel::Result<()> {
    if account.role != role || !account.has_verified_email() {
        return Err(laravel::abort(403));
    }
    Ok(())
}

#[laravel::input]
#[validate(authenticated)]
pub struct BookingReportInput {
    booking_id: String,
    category: String,
    summary: String,
    evidence_notes: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ContentReportInput {
    category: String,
    target_type: String,
    target_id: String,
    guide_slug: Option<String>,
    experience_title: Option<String>,
    summary: String,
    evidence_notes: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ReportModerationInput {
    status: String,
    moderation_action: String,
    admin_notes: String,
}

pub async fn tourist_index(Authenticated(account): Authenticated<Account>) -> laravel::Result<Json<Value>> {
    require(&account, Role::Tourist)?;
    Ok(Json(
        json!({ "data": reports::list_tourist_reports(&account.id).await? }),
    ))
}

pub async fn tourist_store(
    Authenticated(account): Authenticated<Account>,
    Valid(form): Valid<BookingReportInput>,
) -> laravel::Result<Json<Value>> {
    require(&account, Role::Tourist)?;
    Ok(Json(
        reports::submit_booking_report(
            &account.id,
            &account.name,
            &form.booking_id,
            &form.category,
            &form.summary,
            &form.evidence_notes,
        )
        .await?,
    ))
}

pub async fn content_store(
    Authenticated(account): Authenticated<Account>,
    Valid(form): Valid<ContentReportInput>,
) -> laravel::Result<Json<Value>> {
    if !account.has_verified_email() {
        return Err(laravel::abort(403));
    }
    Ok(Json(
        reports::submit_content_report(
            &account.id,
            &account.name,
            &form.category,
            &form.target_type,
            &form.target_id,
            "",
            "",
            form.guide_slug.as_deref().unwrap_or(""),
            form.experience_title.as_deref().unwrap_or(""),
            &form.summary,
            &form.evidence_notes,
        )
        .await?,
    ))
}

pub async fn admin_index(Authenticated(account): Authenticated<Account>) -> laravel::Result<Json<Value>> {
    require(&account, Role::Admin)?;
    Ok(Json(json!({ "data": reports::list_admin_reports().await? })))
}

pub async fn admin_moderate(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<String>,
    Valid(form): Valid<ReportModerationInput>,
) -> laravel::Result<Json<Value>> {
    require(&account, Role::Admin)?;
    Ok(Json(
        reports::moderate_report(
            &account.id,
            &id,
            &form.status,
            &form.moderation_action,
            &form.admin_notes,
        )
        .await?,
    ))
}
