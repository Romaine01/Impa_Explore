use laravel::auth::{Authenticated, MustVerifyEmail};
use laravel::prelude::*;
use laravel::validation::invalid;
use mongodb::bson::{Document, doc};
use serde_json::{Value, json};

use crate::services::{
    accounts::{Account, Role},
    bookings::{self, BookingAction, BookingRequest, DepartureChange, DepartureDraft, OfferDraft},
    mongo,
};

fn require(account: &Account, role: Role) -> laravel::Result<()> {
    if account.role != role || !account.has_verified_email() {
        return Err(laravel::abort(403));
    }
    Ok(())
}

#[laravel::input]
#[validate(authenticated)]
pub struct OfferInput {
    experience_slug: String,
    itinerary_slug: String,
    exclusive_price: String,
    maximum_participants: i32,
    reservation_fee: String,
    cancellation_policy: String,
    cancellation_cutoff_hours: i32,
    inclusions: String,
    exclusions: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct DepartureInput {
    offer_id: String,
    date: String,
    time: String,
    cutoff_date: String,
    cutoff_time: String,
    minimum_participants: i32,
    maximum_participants: i32,
    price_per_person: String,
    open: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub struct BookingInput {
    offer_id: String,
    tour_type: String,
    date: Option<String>,
    departure_id: Option<String>,
    participants: i32,
    transportation: String,
    pickup_location: Option<String>,
    special_requests: Option<String>,
    terms_accepted: bool,
    idempotency_key: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct DecisionInput {
    reason: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct DepartureChangeInput {
    reason: String,
    date: Option<String>,
    time: Option<String>,
    cutoff_date: Option<String>,
    cutoff_time: Option<String>,
}

pub async fn options(Params(slug): Params<String>) -> laravel::Result<Json<Value>> {
    Ok(Json(bookings::options(&slug, None).await?))
}

pub async fn guide_offers(Authenticated(account): Authenticated<Account>) -> laravel::Result<Json<Value>> {
    require(&account, Role::Guide)?;
    let mut cursor = mongo::database()
        .await?
        .collection::<Document>("tour_offers")
        .find(doc! { "guide_id": &account.id })
        .sort(doc! { "updated_at": -1 })
        .limit(100)
        .await
        .map_err(|_| laravel::abort(503))?;
    let mut data = Vec::new();
    while cursor.advance().await.map_err(|_| laravel::abort(503))? {
        let item = cursor.deserialize_current().map_err(|_| laravel::abort(503))?;
        data.push(json!({ "id": item.get_str("_id").unwrap_or(""), "experience_slug": item.get_str("experience_slug").unwrap_or(""), "itinerary_slug": item.get_str("itinerary_slug").unwrap_or(""), "exclusive_price_cents": item.get_i64("exclusive_price_cents").unwrap_or(0), "maximum_participants": item.get_i32("maximum_participants").unwrap_or(0), "reservation_fee_cents": item.get_i64("reservation_fee_cents").unwrap_or(0), "cancellation_policy": item.get_str("cancellation_policy").unwrap_or(""), "cancellation_cutoff_hours": item.get_i32("cancellation_cutoff_hours").unwrap_or(0), "inclusions": item.get_str("inclusions").unwrap_or(""), "exclusions": item.get_str("exclusions").unwrap_or("") }));
    }
    Ok(Json(json!({ "data": data })))
}

pub async fn save_offer(
    Authenticated(account): Authenticated<Account>,
    Valid(form): Valid<OfferInput>,
) -> laravel::Result<Json<Value>> {
    require(&account, Role::Guide)?;
    Ok(Json(
        bookings::save_offer(
            &account.id,
            OfferDraft {
                experience_slug: form.experience_slug,
                itinerary_slug: form.itinerary_slug,
                exclusive_price: form.exclusive_price,
                maximum_participants: form.maximum_participants,
                reservation_fee: form.reservation_fee,
                cancellation_policy: form.cancellation_policy,
                cancellation_cutoff_hours: form.cancellation_cutoff_hours,
                inclusions: form.inclusions,
                exclusions: form.exclusions,
            },
        )
        .await?,
    ))
}

pub async fn departures(Authenticated(account): Authenticated<Account>) -> laravel::Result<Json<Value>> {
    require(&account, Role::Guide)?;
    Ok(Json(json!({ "data": bookings::guide_departures(&account.id).await? })))
}

pub async fn create_departure(
    Authenticated(account): Authenticated<Account>,
    Valid(form): Valid<DepartureInput>,
) -> laravel::Result<Json<Value>> {
    require(&account, Role::Guide)?;
    Ok(Json(
        bookings::create_departure(
            &account.id,
            DepartureDraft {
                offer_id: form.offer_id,
                date: form.date,
                time: form.time,
                cutoff_date: form.cutoff_date,
                cutoff_time: form.cutoff_time,
                minimum_participants: form.minimum_participants,
                maximum_participants: form.maximum_participants,
                price_per_person: form.price_per_person,
                open: form.open,
            },
        )
        .await?,
    ))
}

pub async fn create(
    Authenticated(account): Authenticated<Account>,
    Valid(form): Valid<BookingInput>,
) -> laravel::Result<Json<Value>> {
    require(&account, Role::Tourist)?;
    Ok(Json(
        bookings::create_booking(
            &account.id,
            &account.email,
            &account.name,
            BookingRequest {
                offer_id: form.offer_id,
                tour_type: form.tour_type,
                date: form.date,
                departure_id: form.departure_id,
                participants: form.participants,
                transportation: form.transportation,
                pickup_location: form.pickup_location.unwrap_or_default(),
                special_requests: form.special_requests.unwrap_or_default(),
                terms_accepted: form.terms_accepted,
                idempotency_key: form.idempotency_key,
            },
        )
        .await?,
    ))
}

pub async fn tourist_index(Authenticated(account): Authenticated<Account>) -> laravel::Result<Json<Value>> {
    require(&account, Role::Tourist)?;
    Ok(Json(
        json!({ "data": bookings::list_bookings(&account.id, "tourist").await? }),
    ))
}

pub async fn guide_index(Authenticated(account): Authenticated<Account>) -> laravel::Result<Json<Value>> {
    require(&account, Role::Guide)?;
    Ok(Json(
        json!({ "data": bookings::list_bookings(&account.id, "guide").await? }),
    ))
}

pub async fn tourist_cancel(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<String>,
    Valid(form): Valid<DecisionInput>,
) -> laravel::Result<Json<Value>> {
    require(&account, Role::Tourist)?;
    let reason = form.reason.unwrap_or_default();
    Ok(Json(
        bookings::change_booking(&id, &account.id, "tourist", BookingAction::Cancel, &reason).await?,
    ))
}

pub async fn guide_decide(
    Authenticated(account): Authenticated<Account>,
    Params((id, action)): Params<(String, String)>,
    Valid(form): Valid<DecisionInput>,
) -> laravel::Result<Json<Value>> {
    require(&account, Role::Guide)?;
    let action = match action.as_str() {
        "accept" => BookingAction::Accept {
            payment_required: false,
        },
        "verify-payment" => BookingAction::VerifyPayment,
        "complete" => BookingAction::Complete,
        "decline" => BookingAction::Decline,
        "cancel" => BookingAction::Cancel,
        _ => invalid!(action => "Choose a valid booking action."),
    };
    let reason = form.reason.unwrap_or_default();
    Ok(Json(
        bookings::change_booking(&id, &account.id, "guide", action, &reason).await?,
    ))
}

pub async fn calendar(
    Authenticated(account): Authenticated<Account>,
    Params(month): Params<String>,
) -> laravel::Result<Json<Value>> {
    require(&account, Role::Guide)?;
    Ok(Json(bookings::calendar(&account.id, &month).await?))
}

pub async fn block_date(
    Authenticated(account): Authenticated<Account>,
    Params((date, action)): Params<(String, String)>,
) -> laravel::Result<Json<Value>> {
    require(&account, Role::Guide)?;
    let blocked = match action.as_str() {
        "block" => true,
        "unblock" => false,
        _ => invalid!(action => "Choose block or unblock."),
    };
    bookings::set_block(&account.id, &date, blocked).await?;
    Ok(Json(json!({ "date": date, "blocked": blocked })))
}

pub async fn change_departure(
    Authenticated(account): Authenticated<Account>,
    Params((id, action)): Params<(String, String)>,
    Valid(form): Valid<DepartureChangeInput>,
) -> laravel::Result<Json<Value>> {
    require(&account, Role::Guide)?;
    Ok(Json(
        bookings::change_departure(
            &account.id,
            &id,
            DepartureChange {
                action,
                reason: form.reason,
                date: form.date,
                time: form.time,
                cutoff_date: form.cutoff_date,
                cutoff_time: form.cutoff_time,
            },
        )
        .await?,
    ))
}
