use crate::http::handlers::destinations;
use laravel::prelude::*;
use serde_json::json;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));
    route.get("/v1/destinations", destinations::index);

    route.fallback(async || laravel::abort(404));
}
