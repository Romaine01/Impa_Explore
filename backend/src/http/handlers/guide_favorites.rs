use laravel::auth::{Authenticated, MustVerifyEmail};
use laravel::prelude::*;
use mongodb::IndexModel;
use mongodb::bson::{Document, doc};
use serde_json::{Value, json};

use crate::services::accounts::{Account, Role};
use crate::services::mongo;

fn tourist(account: &Account) -> laravel::Result<()> {
    if account.role != Role::Tourist || !account.has_verified_email() {
        return Err(laravel::abort(403));
    }
    Ok(())
}
fn valid_slug(slug: &str) -> bool {
    !slug.is_empty()
        && slug.len() <= 120
        && slug
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
}
fn database_error(error: mongodb::error::Error) -> laravel::Error {
    tracing::error!(%error, "Guide favorite database operation failed");
    laravel::abort(503)
}
fn public_guide(item: &Document) -> Value {
    json!({ "slug": item.get_str("slug").unwrap_or(""), "name": item.get_str("name").unwrap_or(""),
        "summary": item.get_str("summary").unwrap_or(""), "biography": item.get_str("biography").unwrap_or("") })
}

pub async fn index(Authenticated(account): Authenticated<Account>) -> laravel::Result<Json<Value>> {
    tourist(&account)?;
    let db = mongo::database().await?;
    db.collection::<Document>("guide_favorites")
        .create_index(
            IndexModel::builder()
                .keys(doc! { "tourist_id": 1, "created_at": -1 })
                .build(),
        )
        .await
        .map_err(database_error)?;
    let mut cursor = db
        .collection::<Document>("guide_favorites")
        .find(doc! { "tourist_id": &account.id })
        .sort(doc! { "created_at": -1 })
        .limit(50)
        .await
        .map_err(database_error)?;
    let mut slugs = Vec::new();
    while cursor.advance().await.map_err(database_error)? {
        let record = cursor.deserialize_current().map_err(database_error)?;
        if let Ok(slug) = record.get_str("guide_slug") {
            slugs.push(slug.to_owned());
        }
    }
    let mut guides = Vec::new();
    if !slugs.is_empty() {
        let mut profiles = db
            .collection::<Document>("guide_profiles")
            .find(doc! { "slug": { "$in": &slugs }, "published": true, "approved": true, "status": "active" })
            .await
            .map_err(database_error)?;
        while profiles.advance().await.map_err(database_error)? {
            guides.push(public_guide(&profiles.deserialize_current().map_err(database_error)?));
        }
        guides.sort_by_key(|guide| {
            slugs
                .iter()
                .position(|slug| guide["slug"].as_str() == Some(slug))
                .unwrap_or(usize::MAX)
        });
    }
    Ok(Json(json!({ "data": guides })))
}

pub async fn store(
    Authenticated(account): Authenticated<Account>,
    Params(slug): Params<String>,
) -> laravel::Result<Json<Value>> {
    tourist(&account)?;
    if !valid_slug(&slug) {
        return Err(laravel::abort(422));
    }
    let db = mongo::database().await?;
    let guide = db
        .collection::<Document>("guide_profiles")
        .find_one(doc! { "slug": &slug, "published": true, "approved": true, "status": "active" })
        .await
        .map_err(database_error)?
        .ok_or_else(|| laravel::abort(404))?;
    db.collection::<Document>("guide_favorites")
        .update_one(doc! { "_id": format!("{}:{slug}", account.id) },
            doc! { "$setOnInsert": { "tourist_id": &account.id, "guide_slug": &slug, "created_at": laravel::now().to_string() } })
        .upsert(true).await.map_err(database_error)?;
    Ok(Json(json!({ "data": public_guide(&guide) })))
}

pub async fn destroy(
    Authenticated(account): Authenticated<Account>,
    Params(slug): Params<String>,
) -> laravel::Result<Json<Value>> {
    tourist(&account)?;
    if !valid_slug(&slug) {
        return Err(laravel::abort(422));
    }
    mongo::database()
        .await?
        .collection::<Document>("guide_favorites")
        .delete_one(doc! { "_id": format!("{}:{slug}", account.id), "tourist_id": &account.id })
        .await
        .map_err(database_error)?;
    Ok(Json(json!({ "removed": true })))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn favorites_reject_unsafe_slugs() {
        assert!(valid_slug("local-guide"));
        for slug in ["", "../admin", "Guide", "a?b", "a/b"] {
            assert!(!valid_slug(slug));
        }
    }
}
