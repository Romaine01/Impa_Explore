use laravel::auth::{Authenticated, MustVerifyEmail};
use laravel::prelude::*;
use laravel::validation::invalid;
use mongodb::bson::{Document, doc};
use serde::Serialize;
use serde_json::{Value, json};

use crate::services::{
    accounts::{Account, Role},
    mongo,
};

#[laravel::input]
#[derive(Clone, Serialize)]
pub struct Activity {
    pub day: u8,
    pub time: String,
    pub title: String,
    pub details: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ItineraryInput {
    #[validate(required, min_length(3), max_length(120))]
    title: String,
    #[validate(required, max_length(120))]
    experience_slug: String,
    #[validate(required, max_length(20))]
    tour_type: String,
    #[validate(required, max_length(20))]
    duration_type: String,
    #[validate(required, max_length(200))]
    meeting_point: String,
    #[validate(max_length(1000))]
    instructions: String,
    activities: Vec<Activity>,
    published: bool,
}

fn guide(account: &Account) -> laravel::Result<()> {
    if account.role != Role::Guide || !account.has_verified_email() {
        return Err(laravel::abort(403));
    }
    Ok(())
}

fn validate(form: &ItineraryInput) -> laravel::Result<()> {
    if !matches!(form.tour_type.as_str(), "exclusive" | "joiners" | "both") {
        invalid!(tour_type => "Choose a valid tour type.");
    }
    if !matches!(form.duration_type.as_str(), "half_day" | "full_day" | "multi_day") {
        invalid!(duration_type => "Choose a valid duration.");
    }
    if form.activities.is_empty() || form.activities.len() > 60 {
        invalid!(activities => "Add 1 to 60 activities.");
    }
    for activity in &form.activities {
        if activity.day == 0
            || activity.day > 14
            || activity.title.trim().is_empty()
            || activity.title.len() > 120
            || activity.details.len() > 1000
            || !valid_time(&activity.time)
        {
            invalid!(activities => "Check the day, time, title, and details for each activity.");
        }
    }
    Ok(())
}

fn valid_time(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() == 5
        && bytes[2] == b':'
        && bytes[0].is_ascii_digit()
        && bytes[1].is_ascii_digit()
        && bytes[3].is_ascii_digit()
        && bytes[4].is_ascii_digit()
        && value[0..2].parse::<u8>().is_ok_and(|n| n < 24)
        && value[3..5].parse::<u8>().is_ok_and(|n| n < 60)
}

async fn validate_experience(form: &ItineraryInput) -> laravel::Result<()> {
    if form.published
        && crate::services::public_catalog::detail("experiences", &form.experience_slug)
            .await?
            .is_none()
    {
        invalid!(experience_slug => "Choose a published experience before publishing.");
    }
    Ok(())
}

pub async fn index(Authenticated(account): Authenticated<Account>) -> laravel::Result<Json<Value>> {
    guide(&account)?;
    let mut cursor = mongo::database()
        .await?
        .collection::<Document>("itineraries")
        .find(doc! { "guide_id": &account.id })
        .sort(doc! { "title": 1 })
        .limit(100)
        .await
        .map_err(db_error)?;
    let mut data = Vec::new();
    while cursor.advance().await.map_err(db_error)? {
        let mut item = cursor.deserialize_current().map_err(db_error)?;
        item.remove("_id");
        item.remove("guide_id");
        data.push(item);
    }
    Ok(Json(json!({ "data": data })))
}

pub async fn store(
    Authenticated(account): Authenticated<Account>,
    Valid(form): Valid<ItineraryInput>,
) -> laravel::Result<Json<Value>> {
    guide(&account)?;
    validate(&form)?;
    validate_experience(&form).await?;
    let slug = mongodb::bson::oid::ObjectId::new().to_hex();
    let activities = mongodb::bson::to_bson(&form.activities).map_err(|_| laravel::abort(422))?;
    mongo::database().await?.collection::<Document>("itineraries").insert_one(doc! { "slug": &slug, "guide_id": &account.id, "title": form.title.trim(), "summary": form.instructions.chars().take(160).collect::<String>(), "experience_slug": &form.experience_slug, "tour_type": &form.tour_type, "duration_type": &form.duration_type, "meeting_point": form.meeting_point.trim(), "instructions": &form.instructions, "activities": activities, "published": form.published, "version": 1, "history": [], "updated_at": laravel::now().to_string() }).await.map_err(db_error)?;
    Ok(Json(json!({ "slug": slug })))
}

pub async fn update(
    Authenticated(account): Authenticated<Account>,
    Params(slug): Params<String>,
    Valid(form): Valid<ItineraryInput>,
) -> laravel::Result<Json<Value>> {
    guide(&account)?;
    validate(&form)?;
    validate_experience(&form).await?;
    let collection = mongo::database().await?.collection::<Document>("itineraries");
    let filter = doc! { "slug": &slug, "guide_id": &account.id };
    let old = collection
        .find_one(filter.clone())
        .await
        .map_err(db_error)?
        .ok_or_else(|| laravel::abort(404))?;
    let old_version = old.get_i32("version").unwrap_or(1);
    let activities = mongodb::bson::to_bson(&form.activities).map_err(|_| laravel::abort(422))?;
    let snapshot = doc! { "version": old_version, "title": old.get_str("title").unwrap_or(""), "activities": old.get("activities").cloned().unwrap_or(mongodb::bson::Bson::Array(vec![])), "published": old.get_bool("published").unwrap_or(false), "saved_at": laravel::now().to_string() };
    let result = collection.update_one(doc! { "slug": &slug, "guide_id": &account.id, "version": old_version }, doc! { "$set": { "title": form.title.trim(), "summary": form.instructions.chars().take(160).collect::<String>(), "experience_slug": &form.experience_slug, "tour_type": &form.tour_type, "duration_type": &form.duration_type, "meeting_point": form.meeting_point.trim(), "instructions": &form.instructions, "activities": activities, "published": form.published, "updated_at": laravel::now().to_string() }, "$inc": { "version": 1 }, "$push": { "history": { "$each": [snapshot], "$slice": -20 } } }).await.map_err(db_error)?;
    if result.matched_count == 0 {
        return Err(laravel::abort(409));
    }
    Ok(Json(json!({ "slug": slug, "version": old_version + 1 })))
}

fn db_error(error: mongodb::error::Error) -> laravel::Error {
    tracing::error!(%error, "Itinerary operation failed");
    laravel::abort(503)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn times_are_validated() {
        assert!(valid_time("09:30"));
        assert!(!valid_time("25:00"));
        assert!(!valid_time("9:30"));
    }
}
