use laravel::auth::{Authenticated, MustVerifyEmail};
use laravel::http::Json;
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::{Value, json};

use crate::services::{
    accounts::{Account, Role},
    form_rules, guide_applications, turnstile,
};

#[laravel::input]
#[validate(authenticated)]
pub struct ApplicationInput {
    #[validate(required, max_length(30))]
    phone: String,
    #[validate(required, min_length(20), max_length(4000))]
    experience: String,
    #[validate(required, max_length(1000))]
    specialties: String,
    #[validate(max_length(500))]
    portfolio_url: Option<String>,
    #[validate(required, max_length(255))]
    document_name: String,
    #[validate(required, max_length(2048))]
    turnstile_token: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct DecisionInput {
    #[validate(required)]
    status: String,
}

pub async fn store(
    Authenticated(account): Authenticated<Account>,
    Valid(form): Valid<ApplicationInput>,
) -> laravel::Result<Json<Value>> {
    if account.role != Role::Tourist {
        return Err(laravel::abort(403));
    }
    if !turnstile::verify(&form.turnstile_token, "guide_application").await? {
        invalid!(turnstile_token => "Please complete the security check again.");
    }
    let phone = form_rules::normalize_philippine_mobile(&form.phone).ok_or_else(|| laravel::abort(422))?;
    if let Some(url) = &form.portfolio_url {
        if !url.is_empty() && !form_rules::valid_https_url(url) {
            return Err(laravel::abort(422));
        }
    }
    let app_id = mongodb::bson::oid::ObjectId::new().to_hex();
    let application = guide_applications::GuideApplication {
        id: app_id.clone(),
        user_id: account.id.clone(),
        phone,
        experience: form.experience.trim().to_owned(),
        specialties: form
            .specialties
            .split(',')
            .map(|item| item.trim().to_owned())
            .filter(|item| !item.is_empty())
            .collect(),
        portfolio_url: form.portfolio_url.filter(|item| !item.is_empty()),
        document_name: form.document_name.trim().to_owned(),
        status: "pending".into(),
        created_at: laravel::now().to_string(),
    };
    guide_applications::create(application).await?;
    let _ = crate::services::notifications::queue_notice(crate::services::notifications::Notice {
        key: format!("guide-application:{app_id}:submitted"),
        user_id: Some(account.id),
        to: account.email,
        kind: "guide_application".into(),
        title: "Guide application received".into(),
        message: "Your guide application was submitted for review. You will be notified once an administrator reviews your credentials.".into(),
        link: Some("/apply-as-guide".into()),
    })
    .await;
    Ok(Json(
        json!({ "message": "Your guide application was submitted for review." }),
    ))
}

pub async fn mine(Authenticated(account): Authenticated<Account>) -> laravel::Result<Json<Value>> {
    Ok(Json(
        json!({ "data": guide_applications::for_user(&account.id).await? }),
    ))
}

pub async fn index(Authenticated(account): Authenticated<Account>) -> laravel::Result<Json<Value>> {
    if account.role != Role::Admin || !account.has_verified_email() {
        return Err(laravel::abort(403));
    }
    Ok(Json(json!({ "data": guide_applications::pending().await? })))
}

pub async fn decide(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<String>,
    Valid(form): Valid<DecisionInput>,
) -> laravel::Result<Json<Value>> {
    if account.role != Role::Admin
        || !account.has_verified_email()
        || !matches!(form.status.as_str(), "approved" | "rejected")
    {
        return Err(laravel::abort(403));
    }
    let Some(application) = guide_applications::decide(&id, &form.status).await? else {
        return Err(laravel::abort(404));
    };
    if form.status == "approved" {
        crate::services::accounts::MongoUsers::promote_guide(&application.user_id).await?;
    }
    if let Ok(Some(applicant)) = crate::services::mongo::database()
        .await?
        .collection::<mongodb::bson::Document>("users")
        .find_one(mongodb::bson::doc! { "id": &application.user_id })
        .await
    {
        if let Ok(email) = applicant.get_str("email") {
            let approved = form.status == "approved";
            let _ = crate::services::notifications::queue_notice(crate::services::notifications::Notice {
                key: format!("guide-application:{}:{}", application.id, form.status),
                user_id: Some(application.user_id.clone()),
                to: email.to_owned(),
                kind: "guide_application".into(),
                title: if approved {
                    "Guide application approved".into()
                } else {
                    "Guide application update".into()
                },
                message: if approved {
                    "Your guide application was approved by ImpaExplore. Open your Guide Workspace to set up your profile, itineraries, and booking policies.".into()
                } else {
                    "Your guide application was reviewed and could not be approved at this time. Open your application page for details.".into()
                },
                link: Some(if approved { "/guide/profile".into() } else { "/apply-as-guide".into() }),
            })
            .await;
        }
    }
    Ok(Json(json!({ "status": form.status })))
}
