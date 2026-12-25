use laravel::auth::{
    Auth, Authenticated, EmailVerification, MustVerifyEmail, Passwords, ResetPasswordEmail, UserProvider,
};
use laravel::hash::Password;
use laravel::http::Json;
use laravel::mail;
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::{Value, json};
use sha1::{Digest, Sha1};

use crate::services::accounts::{Account, MongoUsers, Role};
use crate::services::notifications::{Notice, queue_notice};
use crate::services::{admin_mfa, form_rules, password_screen, turnstile};

#[laravel::input]
#[validate(anyone)]
pub struct AdminMfaCode {
    #[validate(required, min_length(6), max_length(32))]
    code: String,
}

fn pending_admin(session: &laravel::session::Session) -> laravel::Result<String> {
    let id = session
        .get::<String>("admin_mfa.pending_id")
        .ok_or_else(|| laravel::abort(403))?;
    let expires = session.get::<i64>("admin_mfa.expires").unwrap_or(0);
    let attempts = session.get::<i32>("admin_mfa.attempts").unwrap_or(0);
    if expires <= chrono::Utc::now().timestamp() || attempts >= 5 {
        session.forget("admin_mfa");
        return Err(laravel::abort(403));
    }
    Ok(id)
}

fn failed_mfa(session: &laravel::session::Session) {
    let attempts = session.get::<i32>("admin_mfa.attempts").unwrap_or(0) + 1;
    session.put("admin_mfa.attempts", attempts);
    if attempts >= 5 {
        session.forget("admin_mfa");
    }
}

async fn finish_admin_mfa(
    auth: Auth<Account>,
    session: laravel::session::Session,
    id: &str,
) -> laravel::Result<Json<Value>> {
    let account = MongoUsers
        .find(&id.to_owned())
        .await?
        .ok_or_else(|| laravel::abort(403))?;
    if account.role != Role::Admin || !account.has_verified_email() {
        return Err(laravel::abort(403));
    }
    let generation = admin_mfa::generation(id).await?.ok_or_else(|| laravel::abort(403))?;
    session.forget("admin_mfa");
    auth.login(&account).await?;
    session.put("admin_mfa_authenticated", json!({ "id": id, "generation": generation }));
    session.put("admin_mfa_recent", chrono::Utc::now().timestamp());
    Ok(Json(json!({ "user": account, "redirect": "/admin/dashboard" })))
}

#[laravel::input]
#[validate(anyone)]
pub struct Registration {
    #[validate(required, min_length(2), max_length(100))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255))]
    email: String,
    #[validate(required, password, confirmed)]
    password: Password,
    #[validate(required, max_length(2048))]
    turnstile_token: String,
}

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required)]
    password: Password,
    #[validate(required, max_length(2048))]
    turnstile_token: String,
}

#[laravel::input]
#[validate(anyone)]
pub struct ForgotPassword {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required, max_length(2048))]
    turnstile_token: String,
}

#[laravel::input]
#[validate(anyone)]
pub struct ResetPassword {
    #[validate(required)]
    token: String,
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required, password, confirmed)]
    password: Password,
    #[validate(required, max_length(2048))]
    turnstile_token: String,
}

#[laravel::query]
pub struct ResetLink {
    #[default]
    email: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ProfileUpdate {
    #[validate(required, min_length(2), max_length(100))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255))]
    email: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct PasswordUpdate {
    #[validate(required)]
    current_password: Password,
    #[validate(required, password, confirmed)]
    password: Password,
}

pub async fn csrf() -> laravel::Result<Json<Value>> {
    Ok(Json(json!({ "token": laravel::session::csrf_token()? })))
}

#[laravel::auth::page(login)]
pub async fn login_page() -> Redirect {
    Redirect::to(format!("{}/login", frontend_origin()))
}

pub async fn register(
    auth: Auth<Account>,
    verification: EmailVerification<Account>,
    Valid(form): Valid<Registration>,
) -> laravel::Result<Json<Value>> {
    if !form_rules::valid_name(&form.name) {
        invalid!(name => "Use letters and ordinary name punctuation only.");
    }
    if !turnstile::verify(&form.turnstile_token, "register").await? {
        invalid!(turnstile_token => "Please complete the security check again.");
    }
    if password_screen::breached(form.password.as_str()).await? {
        invalid!(password => "Choose a password that has not appeared in a data breach.");
    }
    let account = MongoUsers::create_tourist(&form.name, &form.email, form.password.as_str()).await?;
    auth.login(&account).await?;
    verification.send_link(&account).await?;
    Ok(Json(json!({ "user": account, "redirect": "/verify-email" })))
}

pub async fn login(auth: Auth<Account>, Valid(form): Valid<Login>) -> laravel::Result<Json<Value>> {
    if !turnstile::verify(&form.turnstile_token, "login").await? {
        invalid!(turnstile_token => "Please complete the security check again.");
    }
    let Some(account) = auth.validate(&form.email, &form.password).await? else {
        return Err(laravel::abort(422));
    };
    if account.role == Role::Admin {
        return Err(laravel::abort(403));
    }
    auth.login(&account).await?;
    let redirect = if account.has_verified_email() {
        home(&account.role)
    } else {
        verification_page(&account.role)
    };
    Ok(Json(json!({ "redirect": redirect, "user": account })))
}

pub async fn admin_login(
    auth: Auth<Account>,
    session: laravel::session::Session,
    Valid(form): Valid<Login>,
) -> laravel::Result<Json<Value>> {
    if !turnstile::verify(&form.turnstile_token, "admin_login").await? {
        invalid!(turnstile_token => "Please complete the security check again.");
    }
    let Some(account) = auth.validate(&form.email, &form.password).await? else {
        return Err(laravel::abort(422));
    };
    if account.role != Role::Admin {
        return Err(laravel::abort(403));
    }
    if !account.has_verified_email() {
        return Err(laravel::abort(403));
    }
    auth.logout().await?;
    session.invalidate()?;
    session.put("admin_mfa.pending_id", &account.id);
    session.put("admin_mfa.expires", chrono::Utc::now().timestamp() + 300);
    session.put("admin_mfa.attempts", 0);
    let enrolled = admin_mfa::enrolled(&account.id).await?;
    Ok(Json(
        json!({ "redirect": if enrolled { "/admin/mfa/challenge" } else { "/admin/mfa/setup" }, "mfa_required": true }),
    ))
}

pub async fn admin_mfa_status(session: laravel::session::Session) -> laravel::Result<Json<Value>> {
    let id = pending_admin(&session)?;
    Ok(Json(json!({ "enrolled": admin_mfa::enrolled(&id).await? })))
}

pub async fn admin_mfa_setup(session: laravel::session::Session) -> laravel::Result<Json<Value>> {
    let id = pending_admin(&session)?;
    if admin_mfa::enrolled(&id).await? {
        return Err(laravel::abort(403));
    }
    let account = MongoUsers.find(&id).await?.ok_or_else(|| laravel::abort(403))?;
    let (secret, uri) = admin_mfa::begin_enrollment(&id, &account.email).await?;
    Ok(Json(json!({ "secret": secret, "uri": uri })))
}

pub async fn admin_mfa_cancel(session: laravel::session::Session) -> laravel::Result<Json<Value>> {
    let id = pending_admin(&session)?;
    admin_mfa::cancel_enrollment(&id).await?;
    session.forget("admin_mfa");
    Ok(Json(json!({ "cancelled": true })))
}

pub async fn admin_mfa_confirm(
    auth: Auth<Account>,
    session: laravel::session::Session,
    Valid(form): Valid<AdminMfaCode>,
) -> laravel::Result<Json<Value>> {
    let id = pending_admin(&session)?;
    let Some(codes) = admin_mfa::confirm_enrollment(&id, &form.code).await? else {
        failed_mfa(&session);
        return Err(laravel::abort(422));
    };
    let response = finish_admin_mfa(auth, session, &id).await?;
    Ok(Json(
        json!({ "user": response.0["user"], "redirect": "/admin/dashboard", "recovery_codes": codes }),
    ))
}

pub async fn admin_mfa_verify(
    auth: Auth<Account>,
    session: laravel::session::Session,
    Valid(form): Valid<AdminMfaCode>,
) -> laravel::Result<Json<Value>> {
    let id = pending_admin(&session)?;
    let valid = if form.code.len() == 6 {
        admin_mfa::verify_code(&id, &form.code).await?
    } else {
        admin_mfa::use_recovery(&id, &form.code).await?
    };
    if !valid {
        failed_mfa(&session);
        return Err(laravel::abort(422));
    }
    finish_admin_mfa(auth, session, &id).await
}

pub async fn admin_mfa_regenerate(
    Authenticated(account): Authenticated<Account>,
    session: laravel::session::Session,
) -> laravel::Result<Json<Value>> {
    if account.role != Role::Admin || !account.has_verified_email() {
        return Err(laravel::abort(403));
    }
    let marker = session
        .get::<Value>("admin_mfa_authenticated")
        .ok_or_else(|| laravel::abort(403))?;
    if marker["id"] != account.id
        || marker["generation"] != admin_mfa::generation(&account.id).await?.unwrap_or_default()
    {
        return Err(laravel::abort(403));
    }
    if chrono::Utc::now().timestamp() - session.get::<i64>("admin_mfa_recent").unwrap_or(0) > 300 {
        return Err(laravel::abort(403));
    }
    Ok(Json(
        json!({ "recovery_codes": admin_mfa::regenerate_recovery(&account.id).await? }),
    ))
}

pub async fn me(Authenticated(account): Authenticated<Account>) -> Json<Value> {
    Json(json!({ "user": account, "redirect": home(&account.role) }))
}

pub async fn logout(auth: Auth<Account>) -> laravel::Result<Json<Value>> {
    let redirect = match auth.user().await? {
        Some(account) if account.role == Role::Admin => "/admin/login",
        _ => "/login",
    };
    auth.logout().await?;
    Ok(Json(json!({ "redirect": redirect })))
}

pub async fn update_profile(
    Authenticated(account): Authenticated<Account>,
    verification: EmailVerification<Account>,
    Valid(form): Valid<ProfileUpdate>,
) -> laravel::Result<Json<Value>> {
    if !form_rules::valid_name(&form.name) {
        invalid!(name => "Use letters and ordinary name punctuation only.");
    }
    crate::services::accounts::MongoUsers::update_profile(&account.id, &form.name, &form.email).await?;
    let updated = crate::services::accounts::MongoUsers
        .find_for_login(&form.email)
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    verification.send_link(&updated).await?;
    Ok(Json(
        json!({ "message": "Profile saved. Please verify your email again.", "user": updated }),
    ))
}

pub async fn update_password(
    Authenticated(account): Authenticated<Account>,
    auth: Auth<Account>,
    Valid(form): Valid<PasswordUpdate>,
) -> laravel::Result<Json<Value>> {
    let Some(valid) = auth.validate(&account.email, &form.current_password).await? else {
        invalid!(current_password => "The current password is incorrect.");
    };
    if password_screen::breached(form.password.as_str()).await? {
        invalid!(password => "Choose a password that has not appeared in a data breach.");
    }
    crate::services::accounts::MongoUsers::update_password(&valid.id, form.password.as_str()).await?;
    if valid.role == Role::Admin {
        admin_mfa::revoke_sessions(&valid.id).await?;
    }
    auth.logout().await?;
    Ok(Json(json!({ "message": "Password changed. Please sign in again." })))
}

#[laravel::auth::page(verification_notice)]
pub async fn verification_notice(Authenticated(account): Authenticated<Account>) -> Json<Value> {
    Json(json!({ "email": account.email, "verified": account.has_verified_email() }))
}

pub async fn resend_verification(
    Authenticated(account): Authenticated<Account>,
    verification: EmailVerification<Account>,
) -> laravel::Result<Json<Value>> {
    verification.send_link(&account).await?;
    Ok(Json(
        json!({ "message": "If verification is needed, a link has been sent." }),
    ))
}

#[laravel::auth::page(verify_email)]
pub async fn verify_email(
    auth: Auth<Account>,
    verification: EmailVerification<Account>,
    request: laravel::http::Request,
) -> laravel::Result<Redirect> {
    let already_logged_in = auth.user().await?.is_some();
    let account = if already_logged_in {
        verification.verify().await?
    } else {
        // The signed, expiring link proves control of this email even when it
        // opens in a different browser from the registration session.
        request.validate_signature(&[]).map_err(|_| laravel::abort(403))?;
        let id = request.route("id").ok_or_else(|| laravel::abort(403))?;
        let hash = request.route("hash").ok_or_else(|| laravel::abort(403))?;
        let account = MongoUsers
            .find(&id.to_owned())
            .await?
            .ok_or_else(|| laravel::abort(403))?;
        let expected: String = Sha1::digest(account.email.as_bytes())
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        if hash != expected {
            return Err(laravel::abort(403));
        }
        if !account.has_verified_email() {
            MongoUsers.mark_email_as_verified(&account).await?;
        }
        MongoUsers.find(&account.id).await?.ok_or_else(|| laravel::abort(403))?
    };
    if let Err(error) = queue_notice(Notice {
        key: format!("welcome:{}", account.id),
        user_id: Some(account.id.clone()),
        to: account.email.clone(),
        kind: "registration".into(),
        title: "Welcome to ImpaExplore".into(),
        message: "Your email is verified. You can now use your workspace.".into(),
        link: Some(home(&account.role).into()),
    })
    .await
    {
        tracing::error!(%error, "Could not queue welcome notification");
    }
    let destination = if already_logged_in {
        home(&account.role)
    } else if account.role == Role::Admin {
        "/admin/login?verified=1"
    } else {
        "/login?verified=1"
    };
    Ok(Redirect::to(format!("{}{}", frontend_origin(), destination)))
}

pub async fn forgot_password(
    passwords: Passwords<Account>,
    Valid(form): Valid<ForgotPassword>,
) -> laravel::Result<Json<Value>> {
    if !turnstile::verify(&form.turnstile_token, "forgot_password").await? {
        invalid!(turnstile_token => "Please complete the security check again.");
    }
    passwords
        .send_reset_link_with(&form.email, async |account, token| {
            let url = reset_password_url(&frontend_origin(), account.role, &token, &form.email);
            mail::to(&account).queue(ResetPasswordEmail { url, token }).await
        })
        .await?;
    Ok(Json(
        json!({ "message": "If that email has an account, a reset link has been sent." }),
    ))
}

#[laravel::auth::page(reset_password)]
pub async fn reset_link(
    passwords: Passwords<Account>,
    Params(token): Params<String>,
    Query(link): Query<ResetLink>,
) -> laravel::Result<Redirect> {
    let role = passwords
        .validate(&link.email, &token)
        .await?
        .map(|account| account.role)
        .unwrap_or(Role::Tourist);
    Ok(Redirect::to(reset_password_url(
        &frontend_origin(),
        role,
        &token,
        &link.email,
    )))
}

pub async fn reset_password(
    passwords: Passwords<Account>,
    Valid(form): Valid<ResetPassword>,
) -> laravel::Result<Json<Value>> {
    if !turnstile::verify(&form.turnstile_token, "reset_password").await? {
        invalid!(turnstile_token => "Please complete the security check again.");
    }
    if password_screen::breached(form.password.as_str()).await? {
        invalid!(password => "Choose a password that has not appeared in a data breach.");
    }
    passwords.reset(&form.email, &form.token, &form.password).await?;
    if let Some(account) = MongoUsers.find_for_login(&form.email).await? {
        if account.role == Role::Admin {
            admin_mfa::revoke_sessions(&account.id).await?;
        }
    }
    Ok(Json(json!({ "message": "Password reset. Please sign in." })))
}

pub fn home(role: &Role) -> &'static str {
    match role {
        Role::Tourist => "/tourist/dashboard",
        Role::Guide => "/guide/dashboard",
        Role::Admin => "/admin/dashboard",
    }
}

fn verification_page(role: &Role) -> &'static str {
    match role {
        Role::Admin => "/admin/verify-email",
        Role::Tourist | Role::Guide => "/verify-email",
    }
}

fn reset_password_url(origin: &str, role: Role, token: &str, email: &str) -> String {
    let mut query = url::form_urlencoded::Serializer::new(String::new());
    query.append_pair("email", email);
    if role == Role::Admin {
        query.append_pair("token", token);
        format!("{origin}/admin/reset-password?{}", query.finish())
    } else {
        format!("{origin}/reset-password/{token}?{}", query.finish())
    }
}

fn frontend_origin() -> String {
    std::env::var("FRONTEND_URL")
        .unwrap_or_else(|_| "http://localhost:5173".to_owned())
        .trim_end_matches('/')
        .to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn administrator_password_reset_urls_stay_in_the_admin_portal() {
        assert_eq!(
            reset_password_url(
                "https://example.test",
                Role::Admin,
                "reset-token",
                "admin+test@example.com",
            ),
            "https://example.test/admin/reset-password?email=admin%2Btest%40example.com&token=reset-token",
        );
    }

    #[test]
    fn non_administrator_password_reset_urls_keep_the_existing_route() {
        assert_eq!(
            reset_password_url(
                "https://example.test",
                Role::Tourist,
                "reset-token",
                "tourist@example.com",
            ),
            "https://example.test/reset-password/reset-token?email=tourist%40example.com",
        );
    }
}
