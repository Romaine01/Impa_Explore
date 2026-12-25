use laravel::http::Response;
use laravel::prelude::*;
use laravel::storage;

use crate::services::media;

pub async fn show(
    Params((scope, owner, item, filename)): Params<(String, String, String, String)>,
) -> laravel::Result<Response> {
    if ![&scope, &owner, &item, &filename]
        .iter()
        .all(|seg| media::safe_segment(seg))
    {
        return Err(laravel::abort(404));
    }
    let Some(content_type) = media::content_type_for(&filename) else {
        return Err(laravel::abort(404));
    };
    let path = format!("uploads/{scope}/{owner}/{item}/{filename}");
    let bytes = storage::disk("local")?
        .get(&path)
        .await
        .map_err(|_| laravel::abort(404))?;
    Ok(Response::new((
        [
            ("Content-Type", content_type),
            ("X-Content-Type-Options", "nosniff"),
            ("Cache-Control", "public, max-age=86400"),
        ],
        bytes,
    )))
}
