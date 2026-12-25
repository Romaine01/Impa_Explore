use chrono::NaiveDate;
use mongodb::IndexModel;
use mongodb::bson::{Bson, Document, doc};
use serde_json::{Value, json};

use crate::http::handlers::public_catalog::BrowseQuery;
use crate::services::{bookings, mongo, public_catalog};

fn escaped(value: &str) -> String {
    value
        .chars()
        .flat_map(|c| {
            if "\\.*+?^${}()|[]".contains(c) {
                vec!['\\', c]
            } else {
                vec![c]
            }
        })
        .collect()
}

fn term(value: &Option<String>) -> Option<String> {
    value.as_ref().map(|s| s.trim()).filter(|s| !s.is_empty()).map(escaped)
}

fn valid(query: &BrowseQuery) -> bool {
    let price_ok = |price: Option<i64>| price.is_none_or(|value| (0..=10_000_000).contains(&value));
    price_ok(query.min_price)
        && price_ok(query.max_price)
        && query.min_price.zip(query.max_price).is_none_or(|(min, max)| min <= max)
        && query.min_rating.is_none_or(|rating| (1..=5).contains(&rating))
        && query
            .tour_type
            .as_deref()
            .is_none_or(|value| matches!(value, "exclusive" | "joiners"))
        && query
            .transportation
            .as_deref()
            .is_none_or(|value| matches!(value, "4x4" | "van" | "habal_habal"))
        && query
            .sort
            .as_deref()
            .is_none_or(|value| matches!(value, "name" | "price_asc" | "price_desc" | "rating" | "tours"))
        && query.departure_date.as_deref().is_none_or(|value| {
            NaiveDate::parse_from_str(value, "%Y-%m-%d").is_ok_and(|date| {
                date.format("%Y-%m-%d").to_string() == value && value >= bookings::philippine_today().as_str()
            })
        })
}

/// Returns only public fields. Offers count only when their itinerary, tour and destination
/// are currently published. A profile's editable `starting_price` is never used as a tour price.
pub async fn browse(query: &BrowseQuery) -> laravel::Result<Value> {
    if !valid(query) {
        return Err(laravel::abort(422));
    }
    let db = mongo::database().await?;
    public_catalog::ensure_tours_migrated(&db).await?;
    let profiles = db.collection::<Document>("guide_profiles");
    for (collection, keys) in [
        (
            "guide_profiles",
            doc! { "published": 1, "approved": 1, "status": 1, "slug": 1 },
        ),
        ("tour_offers", doc! { "guide_id": 1, "active": 1, "itinerary_slug": 1 }),
        ("itineraries", doc! { "guide_id": 1, "slug": 1, "published": 1 }),
        ("tour_departures", doc! { "offer_id": 1, "date": 1, "status": 1 }),
        ("reviews", doc! { "guide_id": 1, "status": 1, "verified_booking": 1 }),
        ("guide_gallery", doc! { "guide_id": 1, "created_at": 1 }),
    ] {
        db.collection::<Document>(collection)
            .create_index(IndexModel::builder().keys(keys).build())
            .await
            .map_err(database_error)?;
    }

    let mut profile_match = doc! { "published": true, "approved": true, "status": "active" };
    if let Some(regex) = term(&query.search) {
        profile_match.insert(
            "$or",
            vec![
                doc! { "name": { "$regex": &regex, "$options": "i" } },
                doc! { "specialties": { "$regex": &regex, "$options": "i" } },
            ],
        );
    }
    if let Some(regex) = term(&query.specialty) {
        profile_match.insert("specialties", doc! { "$regex": regex, "$options": "i" });
    }
    if let Some(regex) = term(&query.service) {
        profile_match.insert("services", doc! { "$regex": regex, "$options": "i" });
    }

    let today = bookings::philippine_today();
    let now = bookings::now();
    let mut pipeline = vec![doc! { "$match": profile_match }];
    pipeline.push(doc! { "$lookup": {
        "from": "tour_offers", "let": { "guide": "$user_id" }, "pipeline": [
            { "$match": { "$expr": { "$and": [ { "$eq": ["$guide_id", "$$guide"] }, { "$eq": ["$active", true] } ] } } },
            { "$lookup": { "from": "itineraries", "let": { "guide": "$guide_id", "slug": "$itinerary_slug", "tour": "$experience_slug" }, "pipeline": [
                { "$match": { "published": true, "$expr": { "$and": [ { "$eq": ["$guide_id", "$$guide"] }, { "$eq": ["$slug", "$$slug"] }, { "$eq": ["$experience_slug", "$$tour"] } ] } } },
                { "$project": { "tour_type": 1, "activities": 1, "version": 1 } }
            ], "as": "itinerary" } },
            { "$lookup": { "from": "tours", "let": { "slug": "$experience_slug" }, "pipeline": [
                { "$match": { "published": true, "archived": { "$ne": true }, "closed": { "$ne": true }, "$expr": { "$eq": ["$slug", "$$slug"] } } },
                { "$lookup": { "from": "destinations", "let": { "slug": "$destination_slug" }, "pipeline": [
                    { "$match": { "published": true, "archived": { "$ne": true }, "closed": { "$ne": true }, "$expr": { "$eq": ["$slug", "$$slug"] } } },
                    { "$project": { "_id": 1 } }
                ], "as": "destination" } },
                { "$match": { "destination.0": { "$exists": true } } },
                { "$project": { "destination_slug": 1 } }
            ], "as": "tour" } },
            { "$match": { "itinerary.0": { "$exists": true }, "tour.0": { "$exists": true } } },
            { "$lookup": { "from": "tour_departures", "let": { "offer": "$_id", "version": { "$first": "$itinerary.version" } }, "pipeline": [
                { "$match": { "status": "open", "date": { "$gte": &today }, "cutoff_at": { "$gt": now }, "$expr": { "$and": [ { "$eq": ["$offer_id", "$$offer"] }, { "$eq": ["$itinerary_version", "$$version"] } ] } } },
                { "$match": { "$expr": { "$lt": [ { "$add": [ { "$ifNull": ["$held_seats", 0] }, { "$ifNull": ["$confirmed_seats", 0] } ] }, "$maximum_participants" ] } } },
                { "$project": { "date": 1, "price_per_person_cents": 1 } }
            ], "as": "departures" } },
            { "$project": { "_id": 1, "experience_slug": 1, "destination_slug": 1, "exclusive_price_cents": 1, "itinerary": { "$first": "$itinerary" }, "departures": 1 } }
        ], "as": "offers" } });
    pipeline.push(
        doc! { "$lookup": { "from": "reviews", "let": { "guide": "$user_id" }, "pipeline": [
            { "$match": { "status": "published", "booking_status": "completed", "verified_booking": true,
                "$expr": { "$eq": ["$guide_id", "$$guide"] }, "rating": { "$gte": 1, "$lte": 5 } } },
            { "$group": { "_id": Bson::Null, "average_rating": { "$avg": "$rating" }, "review_count": { "$sum": 1 } } }
        ], "as": "rating_data" } },
    );
    pipeline.push(doc! { "$lookup": { "from": "transportation_options", "let": { "guide": "$user_id" }, "pipeline": [
        { "$match": { "available": true, "mode": { "$in": ["4x4", "van", "habal_habal"] }, "$expr": { "$eq": ["$guide_id", "$$guide"] } } },
        { "$project": { "mode": 1, "_id": 0 } }
    ], "as": "transport_options" } });
    pipeline.push(
        doc! { "$lookup": { "from": "guide_gallery", "let": { "guide": "$user_id" }, "pipeline": [
            { "$match": { "$expr": { "$eq": ["$guide_id", "$$guide"] } } },
            { "$sort": { "created_at": 1 } }, { "$limit": 1 }, { "$project": { "url": 1, "alt": 1, "_id": 0 } }
        ], "as": "gallery_photo" } },
    );
    pipeline.push(doc! { "$addFields": {
        "published_tour_count": { "$size": { "$setUnion": [ { "$map": { "input": "$offers", "as": "o", "in": "$$o.experience_slug" } }, [] ] } },
        "rating": { "$first": "$rating_data" },
        "offer_prices": { "$filter": { "input": { "$map": { "input": "$offers", "as": "o", "in": { "$cond": [ { "$and": [ { "$in": ["$$o.itinerary.tour_type", ["exclusive", "both"]] }, { "$gt": ["$$o.exclusive_price_cents", 0] } ] }, "$$o.exclusive_price_cents", Bson::Null ] } } }, "as": "p", "cond": { "$ne": ["$$p", Bson::Null] } } },
        "departure_prices": { "$reduce": { "input": "$offers", "initialValue": [], "in": { "$concatArrays": ["$$value", { "$map": { "input": "$$this.departures", "as": "d", "in": "$$d.price_per_person_cents" } } ] } } },
        "transportation_modes": { "$map": { "input": "$transport_options", "as": "t", "in": "$$t.mode" } }
    } });
    let price_sources = match query.tour_type.as_deref() {
        Some("exclusive") => doc! { "$concatArrays": ["$offer_prices", []] },
        Some("joiners") => doc! { "$concatArrays": ["$departure_prices", []] },
        _ => doc! { "$concatArrays": ["$offer_prices", "$departure_prices"] },
    };
    pipeline.push(doc! { "$addFields": {
        "all_prices": price_sources,
        "average_rating": "$rating.average_rating", "review_count": { "$ifNull": ["$rating.review_count", 0] },
        "photo_url": { "$first": "$gallery_photo.url" }, "photo_alt": { "$first": "$gallery_photo.alt" }
    } });
    pipeline.push(doc! { "$addFields": { "starting_price_cents": { "$cond": [ { "$gt": [ { "$size": "$all_prices" }, 0 ] }, { "$min": "$all_prices" }, Bson::Null ] } } });
    pipeline
        .push(doc! { "$addFields": { "price_sort_asc": { "$ifNull": ["$starting_price_cents", 9_999_999_999_i64] } } });

    let mut predicates = Vec::<Document>::new();
    if let Some(regex) = term(&query.destination) {
        predicates.push(doc! { "$or": [ { "destinations": { "$regex": &regex, "$options": "i" } }, { "offers.destination_slug": { "$regex": regex, "$options": "i" } } ] });
    }
    if let Some(regex) = term(&query.activity) {
        predicates.push(doc! { "offers.itinerary.activities.title": { "$regex": regex, "$options": "i" } });
    }
    if let Some(value) = &query.tour_type {
        let allowed = if value == "exclusive" {
            vec!["exclusive", "both"]
        } else {
            vec!["joiners", "both"]
        };
        predicates.push(doc! { "offers.itinerary.tour_type": { "$in": allowed } });
    }
    if let Some(value) = &query.transportation {
        predicates.push(doc! { "transportation_modes": value });
    }
    if let Some(value) = query.min_price {
        predicates.push(doc! { "starting_price_cents": { "$gte": value * 100 } });
    }
    if let Some(value) = query.max_price {
        predicates.push(doc! { "starting_price_cents": { "$lte": value * 100 } });
    }
    if let Some(value) = query.min_rating {
        predicates.push(doc! { "average_rating": { "$gte": value } });
    }
    if let Some(value) = &query.departure_date {
        predicates.push(doc! { "offers.departures.date": value });
    }
    if !predicates.is_empty() {
        pipeline.push(doc! { "$match": { "$and": predicates } });
    }

    let sort = match query.sort.as_deref().unwrap_or("name") {
        "price_asc" => doc! { "price_sort_asc": 1, "name": 1 },
        "price_desc" => doc! { "starting_price_cents": -1, "name": 1 },
        "rating" => doc! { "average_rating": -1, "review_count": -1, "name": 1 },
        "tours" => doc! { "published_tour_count": -1, "name": 1 },
        _ => doc! { "name": 1, "slug": 1 },
    };
    pipeline.push(doc! { "$sort": sort });
    pipeline.push(doc! { "$facet": {
        "meta": [ { "$count": "total" } ],
        "data": [ { "$skip": i64::from(query.page - 1) * 12 }, { "$limit": 12 },
            { "$project": { "_id": 0, "slug": 1, "name": 1, "summary": 1, "biography": 1, "image_url": 1, "cover_image": 1, "cover_alt": 1, "specialties": 1, "destinations": 1, "messenger_url": 1,
                "photo_url": 1, "photo_alt": 1, "published_tour_count": 1, "starting_price_cents": 1, "average_rating": 1, "review_count": 1 } } ]
    } });
    let mut cursor = profiles.aggregate(pipeline).await.map_err(database_error)?;
    let result = if cursor.advance().await.map_err(database_error)? {
        cursor.deserialize_current().map_err(database_error)?
    } else {
        Document::new()
    };
    let total = result
        .get_array("meta")
        .ok()
        .and_then(|items| items.first())
        .and_then(Bson::as_document)
        .and_then(|meta| {
            meta.get_i32("total")
                .ok()
                .map(i64::from)
                .or_else(|| meta.get_i64("total").ok())
        })
        .unwrap_or(0);
    let data = result.get_array("data").cloned().unwrap_or_default();
    Ok(
        json!({ "data": data, "page": query.page, "page_size": 12, "total": total,
        "has_more": i64::from(query.page) * 12 < total }),
    )
}

fn database_error(error: mongodb::error::Error) -> laravel::Error {
    tracing::error!(%error, "Guide marketplace query failed");
    laravel::abort(503)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_invalid_filters() {
        let mut query = BrowseQuery {
            search: None,
            destination: None,
            specialty: None,
            service: None,
            activity: None,
            tour_type: None,
            transportation: None,
            min_price: None,
            max_price: None,
            min_rating: None,
            departure_date: None,
            sort: None,
            page: 1,
        };
        assert!(valid(&query));
        query.tour_type = Some("other".into());
        assert!(!valid(&query));
        query.tour_type = None;
        query.min_price = Some(500);
        query.max_price = Some(100);
        assert!(!valid(&query));
        query.min_price = None;
        query.max_price = None;
        query.departure_date = Some("2026-02-30".into());
        assert!(!valid(&query));
    }
}
