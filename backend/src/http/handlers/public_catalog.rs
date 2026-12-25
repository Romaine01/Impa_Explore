use laravel::prelude::*;
use serde_json::{Value, json};

use crate::services::public_catalog as catalog;

#[laravel::query]
pub struct BrowseQuery {
    pub search: Option<String>,
    pub destination: Option<String>,
    pub specialty: Option<String>,
    pub service: Option<String>,
    pub activity: Option<String>,
    pub tour_type: Option<String>,
    pub transportation: Option<String>,
    pub min_price: Option<i64>,
    pub max_price: Option<i64>,
    pub min_rating: Option<i32>,
    pub departure_date: Option<String>,
    pub sort: Option<String>,
    #[default = 1]
    pub page: u32,
}

pub async fn browse(Params(kind): Params<String>, Query(query): Query<BrowseQuery>) -> laravel::Result<Json<Value>> {
    if query.page == 0
        || query.page > 100
        || [
            &query.search,
            &query.destination,
            &query.specialty,
            &query.service,
            &query.activity,
        ]
        .iter()
        .any(|value| value.as_ref().is_some_and(|s| s.len() > 100))
    {
        return Err(laravel::abort(422));
    }
    let collection = match kind.as_str() {
        "destinations" => "destinations",
        "tours" => "tours",
        "guides" => "guide_profiles",
        _ => return Err(laravel::abort(404)),
    };
    if collection == "guide_profiles" {
        let result = crate::services::guide_marketplace::browse(&query).await?;
        return Ok(Json(result));
    }
    if collection != "guide_profiles"
        && (query.destination.is_some()
            || query.specialty.is_some()
            || query.service.is_some()
            || query.activity.is_some()
            || query.tour_type.is_some()
            || query.transportation.is_some()
            || query.min_price.is_some()
            || query.max_price.is_some()
            || query.min_rating.is_some()
            || query.departure_date.is_some()
            || query.sort.is_some())
    {
        return Err(laravel::abort(422));
    }
    let (data, has_more) = catalog::browse(
        collection,
        query.search.as_deref(),
        query.destination.as_deref(),
        query.specialty.as_deref(),
        query.service.as_deref(),
        query.page,
    )
    .await?;
    Ok(Json(json!({ "data": data, "page": query.page, "has_more": has_more })))
}

pub async fn tours() -> laravel::Result<Json<Value>> {
    Ok(Json(json!({ "data": catalog::tours().await? })))
}

pub async fn guides() -> laravel::Result<Json<Value>> {
    Ok(Json(json!({ "data": catalog::guides().await? })))
}

pub async fn reviews() -> laravel::Result<Json<Value>> {
    Ok(Json(json!({ "data": catalog::reviews().await? })))
}

pub async fn itineraries() -> laravel::Result<Json<Value>> {
    Ok(Json(json!({ "data": catalog::itineraries().await? })))
}

pub async fn destination(Params(slug): Params<String>) -> laravel::Result<Json<Value>> {
    let item = catalog::detail("destinations", &slug)
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    let tours = catalog::tours_for_destination(&slug).await?;
    let advisories = crate::services::safety::public_advisories_for_destination(&slug).await?;
    Ok(Json(
        json!({ "data": item, "tours": tours, "experiences": tours, "advisories": advisories }),
    ))
}

pub async fn tour(Params(slug): Params<String>) -> laravel::Result<Json<Value>> {
    let item = catalog::detail("tours", &slug)
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    let itineraries = catalog::published_itineraries_for("experience_slug", &slug).await?;
    let guides = catalog::guides_for_tour(&slug).await?;
    Ok(Json(
        json!({ "data": item, "itineraries": itineraries, "guides": guides }),
    ))
}

pub async fn guide(Params(slug): Params<String>) -> laravel::Result<Json<Value>> {
    let item = catalog::detail("guide_profiles", &slug)
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    let owner = crate::services::mongo::database()
        .await?
        .collection::<mongodb::bson::Document>("guide_profiles")
        .find_one(mongodb::bson::doc! { "slug": &slug, "published": true, "approved": true, "status": "active" })
        .await
        .map_err(|_| laravel::abort(503))?
        .ok_or_else(|| laravel::abort(404))?;
    let itineraries = match owner.get_str("user_id") {
        Ok(id) => catalog::published_itineraries_for("guide_id", id).await?,
        Err(_) => Vec::new(),
    };
    let tours = match owner.get_str("user_id") {
        Ok(id) => catalog::tours_for_guide(id).await?,
        Err(_) => Vec::new(),
    };
    let mut photos = Vec::new();
    if let Ok(id) = owner.get_str("user_id") {
        let mut cursor = crate::services::mongo::database()
            .await?
            .collection::<mongodb::bson::Document>("guide_gallery")
            .find(mongodb::bson::doc! { "guide_id": id })
            .sort(mongodb::bson::doc! { "created_at": 1 })
            .limit(20)
            .await
            .map_err(|_| laravel::abort(503))?;
        while cursor.advance().await.map_err(|_| laravel::abort(503))? {
            let record = cursor.deserialize_current().map_err(|_| laravel::abort(503))?;
            photos.push(
                json!({ "url": record.get_str("url").unwrap_or(""), "alt": record.get_str("alt").unwrap_or("") }),
            );
        }
    }
    let reviews = match owner.get_str("user_id") {
        Ok(id) => catalog::verified_reviews_for(id).await?,
        Err(_) => Vec::new(),
    };
    let rating_summary = match owner.get_str("user_id") {
        Ok(id) => crate::services::reviews::guide_rating_summary(id).await?,
        Err(_) => json!({ "average_rating": null, "review_count": 0 }),
    };
    Ok(Json(
        json!({ "data": item, "itineraries": itineraries, "tours": tours, "experiences": tours, "photos": photos, "reviews": reviews, "rating_summary": rating_summary }),
    ))
}
