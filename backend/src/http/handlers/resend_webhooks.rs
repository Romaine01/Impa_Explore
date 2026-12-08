use laravel::prelude::*;
use serde_json::{Value, json};

use crate::services::{notifications, resend_signature};

pub async fn receive(request: Request) -> laravel::Result<Json<Value>> {
    let secret = std::env::var("RESEND_WEBHOOK_SECRET").map_err(|_| laravel::abort(503))?;
    let raw = request.content().ok_or_else(|| laravel::abort(400))?;
    let body = std::str::from_utf8(raw.as_ref()).map_err(|_| laravel::abort(400))?;
    let id = request.header("svix-id").ok_or_else(|| laravel::abort(400))?;
    let timestamp = request.header("svix-timestamp").ok_or_else(|| laravel::abort(400))?;
    let signature = request.header("svix-signature").ok_or_else(|| laravel::abort(400))?;
    if !resend_signature::verify(&secret, id, timestamp, signature, body) {
        return Err(laravel::abort(400));
    }
    let event: Value = serde_json::from_str(body).map_err(|_| laravel::abort(400))?;
    let event_type = event
        .get("type")
        .and_then(Value::as_str)
        .ok_or_else(|| laravel::abort(400))?;
    let email_id = event
        .pointer("/data/email_id")
        .and_then(Value::as_str)
        .ok_or_else(|| laravel::abort(400))?;
    notifications::apply_webhook(id, email_id, event_type).await?;
    Ok(Json(json!({ "received": true })))
}
