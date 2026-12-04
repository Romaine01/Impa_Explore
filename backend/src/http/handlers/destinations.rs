use laravel::prelude::*;
use serde_json::json;

use crate::services::catalog;

pub async fn index() -> laravel::Result<Json<serde_json::Value>> {
    let destinations = catalog::published_destinations().await.map_err(|error| {
        tracing::error!(%error, "destination catalog unavailable");
        laravel::abort(503)
    })?;
    Ok(Json(json!({ "data": destinations })))
}
