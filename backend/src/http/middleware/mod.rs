mod handle_inertia_requests;

use laravel::http::{Next, middleware};
use laravel::prelude::*;

pub use handle_inertia_requests::HandleInertiaRequests;

#[middleware]
pub async fn example_middleware(request: Request, next: Next) -> Response {
    next.run(request).await
}

#[middleware]
pub async fn admin_mfa_gate(request: Request, next: Next) -> laravel::Result<Response> {
    let path = request.path().trim_start_matches('/');
    let exempt = matches!(
        path,
        "api/v1/auth/csrf"
            | "api/v1/auth/logout"
            | "api/v1/auth/admin-login"
            | "api/v1/auth/forgot-password"
            | "api/v1/auth/reset-password"
    ) || path.starts_with("api/v1/auth/admin-mfa/");
    if path.starts_with("api/v1/") && !exempt {
        let session = request.session()?;
        let authenticated_id = session
            .get::<serde_json::Value>("_auth.web")
            .as_ref()
            .and_then(|value| value.get("id"))
            .and_then(serde_json::Value::as_str)
            .map(str::to_owned);
        if let Some(id) = authenticated_id {
            let users = crate::services::mongo::database()
                .await?
                .collection::<mongodb::bson::Document>("users");
            let user = users
                .find_one(mongodb::bson::doc! { "id": &id })
                .await
                .map_err(|_| laravel::abort(503))?;
            if user.as_ref().and_then(|item| item.get_str("role").ok()) == Some("admin") {
                let marker = session
                    .get::<serde_json::Value>("admin_mfa_authenticated")
                    .ok_or_else(|| laravel::abort(403))?;
                let expected = marker
                    .get("generation")
                    .and_then(serde_json::Value::as_str)
                    .ok_or_else(|| laravel::abort(403))?;
                if marker.get("id").and_then(serde_json::Value::as_str) != Some(id.as_str())
                    || crate::services::admin_mfa::generation(&id).await?.as_deref() != Some(expected)
                {
                    return Err(laravel::abort(403));
                }
            }
        }
    }
    Ok(next.run(request).await)
}
