use laravel::auth::Authenticated;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::services::{accounts::Account, notifications};

pub async fn index(Authenticated(account): Authenticated<Account>) -> laravel::Result<Json<Value>> {
    let items = notifications::list_for_user(&account.id).await?;
    let unread_count = notifications::unread_count_for_user(&account.id).await?;
    Ok(Json(json!({ "data": items, "unread_count": unread_count })))
}

pub async fn read_all(Authenticated(account): Authenticated<Account>) -> laravel::Result<Json<Value>> {
    let updated = notifications::mark_all_read(&account.id).await?;
    Ok(Json(json!({ "read_all": true, "updated": updated })))
}

pub async fn read(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<String>,
) -> laravel::Result<Json<Value>> {
    if !notifications::mark_read(&account.id, &id).await? {
        return Err(laravel::abort(404));
    }
    Ok(Json(json!({ "read": true })))
}

pub async fn unread(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<String>,
) -> laravel::Result<Json<Value>> {
    if !notifications::mark_unread(&account.id, &id).await? {
        return Err(laravel::abort(404));
    }
    Ok(Json(json!({ "read": false })))
}
