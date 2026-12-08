use laravel::auth::{Authenticated, MustVerifyEmail};
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::services::{
    accounts::{Account, Role},
    safety::{self, OperationalIssueDraft, RestrictionDraft},
};

fn require(account: &Account, role: Role) -> laravel::Result<()> {
    if account.role != role || !account.has_verified_email() {
        return Err(laravel::abort(403));
    }
    Ok(())
}

#[laravel::input]
#[validate(authenticated)]
pub struct RestrictionInput {
    destination_slug: String,
    severity: String,
    title: String,
    details: String,
    access_requirements: String,
    emergency_contact: String,
    active: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub struct RestrictionToggleInput {
    active: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub struct OperationalIssueInput {
    target_kind: String,
    target_id: String,
    issue_type: String,
    summary: String,
    details: String,
    notify_tourists: bool,
}

pub async fn admin_restrictions(Authenticated(account): Authenticated<Account>) -> laravel::Result<Json<Value>> {
    require(&account, Role::Admin)?;
    Ok(Json(json!({ "data": safety::list_admin_restrictions().await? })))
}

pub async fn admin_store_restriction(
    Authenticated(account): Authenticated<Account>,
    Valid(form): Valid<RestrictionInput>,
) -> laravel::Result<Json<Value>> {
    require(&account, Role::Admin)?;
    Ok(Json(
        safety::publish_destination_restriction(
            &account.id,
            RestrictionDraft {
                destination_slug: form.destination_slug,
                severity: form.severity,
                title: form.title,
                details: form.details,
                access_requirements: form.access_requirements,
                emergency_contact: form.emergency_contact,
                active: form.active,
            },
        )
        .await?,
    ))
}

pub async fn admin_toggle_restriction(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<String>,
    Valid(form): Valid<RestrictionToggleInput>,
) -> laravel::Result<Json<Value>> {
    require(&account, Role::Admin)?;
    Ok(Json(
        safety::set_restriction_active(&account.id, &id, form.active).await?,
    ))
}

pub async fn guide_issues(Authenticated(account): Authenticated<Account>) -> laravel::Result<Json<Value>> {
    require(&account, Role::Guide)?;
    Ok(Json(
        json!({ "data": safety::list_guide_operational_issues(&account.id).await? }),
    ))
}

pub async fn guide_store_issue(
    Authenticated(account): Authenticated<Account>,
    Valid(form): Valid<OperationalIssueInput>,
) -> laravel::Result<Json<Value>> {
    require(&account, Role::Guide)?;
    Ok(Json(
        safety::report_operational_issue(
            &account.id,
            OperationalIssueDraft {
                target_kind: form.target_kind,
                target_id: form.target_id,
                issue_type: form.issue_type,
                summary: form.summary,
                details: form.details,
                notify_tourists: form.notify_tourists,
            },
        )
        .await?,
    ))
}
