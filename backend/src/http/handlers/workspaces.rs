use laravel::auth::{Authenticated, MustVerifyEmail};
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::services::accounts::{Account, Role};

pub async fn tourist(Authenticated(account): Authenticated<Account>) -> laravel::Result<Json<Value>> {
    workspace(&account, Role::Tourist)
}

pub async fn guide(Authenticated(account): Authenticated<Account>) -> laravel::Result<Json<Value>> {
    workspace(&account, Role::Guide)
}

pub async fn admin(Authenticated(account): Authenticated<Account>) -> laravel::Result<Json<Value>> {
    workspace(&account, Role::Admin)
}

fn workspace(account: &Account, expected: Role) -> laravel::Result<Json<Value>> {
    if account.role != expected {
        return Err(laravel::abort(403));
    }
    if !account.has_verified_email() {
        return Err(laravel::abort(403));
    }
    Ok(Json(json!({ "user": account })))
}
