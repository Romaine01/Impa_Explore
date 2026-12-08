use app::services::{
    bookings::{self, BookingAction, BookingRequest, DepartureChange, DepartureDraft, OfferDraft},
    mongo,
};
use chrono::{Duration, FixedOffset, Utc};
use mongodb::bson::{Bson, Document, doc};

fn request(tourist: &str, offer: &str, departure: &str) -> BookingRequest {
    BookingRequest {
        offer_id: offer.into(),
        tour_type: "joiners".into(),
        date: None,
        departure_id: Some(departure.into()),
        participants: 1,
        transportation: "own".into(),
        pickup_location: String::new(),
        special_requests: String::new(),
        terms_accepted: true,
        idempotency_key: format!("test-{tourist}-abcdefghijklmnop"),
    }
}

fn exclusive(tourist: &str, offer: &str, date: &str) -> BookingRequest {
    BookingRequest {
        offer_id: offer.into(),
        tour_type: "exclusive".into(),
        date: Some(date.into()),
        departure_id: None,
        participants: 2,
        transportation: "van".into(),
        pickup_location: String::new(),
        special_requests: String::new(),
        terms_accepted: true,
        idempotency_key: format!("exclusive-{tourist}-abcdefghijk"),
    }
}

#[tokio::test]
async fn concurrent_joiners_never_exceed_capacity_and_release_on_cancel() {
    let app = app::testing::create();
    app.scope(|| async { scenario().await }).await;
}

async fn scenario() {
    let offset = FixedOffset::east_opt(8 * 3600).unwrap();
    let stamp = mongodb::bson::oid::ObjectId::new().to_hex();
    let database = format!("impa_booking_test_{stamp}");
    // This integration test is isolated from the application database and always drops its fixtures.
    unsafe {
        std::env::set_var("MONGODB_DATABASE", &database);
        std::env::set_var("BOOKING_PENDING_HOURS", "168");
        std::env::set_var("BOOKING_PAYMENT_HOURS", "168");
    }
    let db = mongo::database().await.expect("replica set database");
    let guide = format!("guide-{stamp}");
    let experience = format!("experience-{stamp}");
    let destination = format!("destination-{stamp}");
    let itinerary = format!("itinerary-{stamp}");
    let departure_day = (Utc::now().with_timezone(&offset) + Duration::days(3))
        .format("%Y-%m-%d")
        .to_string();
    let cutoff = Utc::now().with_timezone(&offset) + Duration::hours(1);
    db.collection::<Document>("users").insert_one(doc! { "id": &guide, "role": "guide", "status": "active", "email": "guide@example.test", "email_verified_at": "verified" }).await.unwrap();
    db.collection::<Document>("guide_profiles").insert_one(doc! { "user_id": &guide, "slug": &guide, "name": "Test guide", "published": true, "approved": true, "status": "active" }).await.unwrap();
    db.collection::<Document>("destinations")
        .insert_one(doc! { "slug": &destination, "published": true })
        .await
        .unwrap();
    db.collection::<Document>("experiences").insert_one(doc! { "slug": &experience, "title": "Test experience", "destination_slug": &destination, "published": true }).await.unwrap();
    db.collection::<Document>("itineraries").insert_one(doc! { "slug": &itinerary, "guide_id": &guide, "experience_slug": &experience, "title": "Test itinerary", "tour_type": "both", "published": true, "version": 1, "activities": [{ "day": 1, "time": "08:00", "title": "Walk", "details": "Test" }] }).await.unwrap();
    let offer = bookings::save_offer(
        &guide,
        OfferDraft {
            experience_slug: experience.clone(),
            itinerary_slug: itinerary.clone(),
            exclusive_price: "1000.00".into(),
            maximum_participants: 3,
            reservation_fee: "0".into(),
            cancellation_policy: "Cancellation allowed until one day before departure.".into(),
            cancellation_cutoff_hours: 24,
            inclusions: String::new(),
            exclusions: String::new(),
        },
    )
    .await
    .expect("offer");
    let offer_id = offer["id"].as_str().unwrap();
    let departure = bookings::create_departure(
        &guide,
        DepartureDraft {
            offer_id: offer_id.into(),
            date: departure_day.clone(),
            time: "08:00".into(),
            cutoff_date: cutoff.format("%Y-%m-%d").to_string(),
            cutoff_time: cutoff.format("%H:%M").to_string(),
            minimum_participants: 1,
            maximum_participants: 1,
            price_per_person: "500.00".into(),
            open: true,
        },
    )
    .await
    .expect("departure");
    let departure_id = departure["id"].as_str().unwrap();
    let public = bookings::options(&experience, Some(&guide))
        .await
        .expect("public booking options");
    assert_eq!(public["offers"].as_array().unwrap().len(), 1);
    assert_eq!(public["departures"].as_array().unwrap().len(), 1);
    db.collection::<Document>("itineraries")
        .update_one(doc! { "slug": &itinerary }, doc! { "$set": { "version": 2 } })
        .await
        .unwrap();
    let changed_schedule = bookings::options(&experience, Some(&guide))
        .await
        .expect("options after itinerary edit");
    assert!(
        changed_schedule["departures"].as_array().unwrap().is_empty(),
        "a departure tied to an older itinerary must not appear bookable"
    );
    assert!(
        bookings::create_booking(
            "old-itinerary",
            "old@example.test",
            "Old itinerary",
            request("old", offer_id, departure_id)
        )
        .await
        .is_err(),
        "a stale departure must reject new seats"
    );
    db.collection::<Document>("itineraries")
        .update_one(doc! { "slug": &itinerary }, doc! { "$set": { "version": 1 } })
        .await
        .unwrap();
    let departures = db.collection::<Document>("tour_departures");
    let original_cutoff = departures
        .find_one(doc! { "_id": departure_id })
        .await
        .unwrap()
        .unwrap()
        .get_datetime("cutoff_at")
        .unwrap()
        .to_owned();
    departures.update_one(doc! { "_id": departure_id }, doc! { "$set": { "cutoff_at": mongodb::bson::DateTime::from_millis(Utc::now().timestamp_millis() - 1_000) } }).await.unwrap();
    let closed_options = bookings::options(&experience, Some(&guide))
        .await
        .expect("public options after cutoff");
    assert!(
        closed_options["departures"].as_array().unwrap().is_empty(),
        "past-cutoff departures must not appear bookable"
    );
    departures
        .update_one(
            doc! { "_id": departure_id },
            doc! { "$set": { "cutoff_at": original_cutoff } },
        )
        .await
        .unwrap();
    db.collection::<Document>("itineraries")
        .update_one(
            doc! { "slug": &itinerary },
            doc! { "$set": { "tour_type": "exclusive" } },
        )
        .await
        .unwrap();
    assert!(
        bookings::create_booking(
            "wrong-type",
            "wrong@example.test",
            "Wrong type",
            request("wrong", offer_id, departure_id)
        )
        .await
        .is_err(),
        "Joiners booking must reject an Exclusive-only itinerary"
    );
    db.collection::<Document>("itineraries")
        .update_one(doc! { "slug": &itinerary }, doc! { "$set": { "tour_type": "both" } })
        .await
        .unwrap();
    let (first, second) = tokio::join!(
        bookings::create_booking(
            "tourist-one",
            "one@example.test",
            "One",
            request("one", offer_id, departure_id)
        ),
        bookings::create_booking(
            "tourist-two",
            "two@example.test",
            "Two",
            request("two", offer_id, departure_id)
        )
    );
    assert_eq!(
        usize::from(first.is_ok()) + usize::from(second.is_ok()),
        1,
        "one seat admits exactly one request"
    );
    let winner = first.or(second).unwrap();
    let record = db
        .collection::<Document>("tour_departures")
        .find_one(doc! { "_id": departure_id })
        .await
        .unwrap()
        .unwrap();
    assert_eq!(record.get_i32("held_seats").unwrap(), 1);
    assert_eq!(record.get_i32("confirmed_seats").unwrap(), 0);
    let booking_id = winner["id"].as_str().unwrap();
    assert!(
        bookings::list_bookings("another-guide", "guide")
            .await
            .unwrap()
            .is_empty(),
        "a guide must not see another guide's bookings"
    );
    assert!(
        bookings::change_booking(
            booking_id,
            "another-guide",
            "guide",
            BookingAction::Accept {
                payment_required: false
            },
            ""
        )
        .await
        .is_err(),
        "a guide must not accept another guide's booking"
    );
    assert!(
        bookings::change_departure(
            "another-guide",
            departure_id,
            DepartureChange {
                action: "close".into(),
                reason: String::new(),
                date: None,
                time: None,
                cutoff_date: None,
                cutoff_time: None
            }
        )
        .await
        .is_err(),
        "a guide must not change another guide's departure"
    );
    let pending_record = db
        .collection::<Document>("tourist_bookings")
        .find_one(doc! { "_id": booking_id })
        .await
        .unwrap()
        .unwrap();
    assert!(
        pending_record.get_datetime("expires_at").unwrap() <= record.get_datetime("start_at").unwrap(),
        "pending hold must expire by departure start"
    );
    let owner = if db
        .collection::<Document>("tourist_bookings")
        .find_one(doc! { "_id": booking_id, "tourist_id": "tourist-one" })
        .await
        .unwrap()
        .is_some()
    {
        "tourist-one"
    } else {
        "tourist-two"
    };
    bookings::change_booking(booking_id, owner, "tourist", BookingAction::Cancel, "Changed plans")
        .await
        .expect("cancel");
    let record = db
        .collection::<Document>("tour_departures")
        .find_one(doc! { "_id": departure_id })
        .await
        .unwrap()
        .unwrap();
    assert_eq!(record.get_i32("held_seats").unwrap(), 0);
    assert_eq!(record.get_str("status").unwrap(), "open");
    let retry = bookings::create_booking(
        "tourist-three",
        "three@example.test",
        "Three",
        request("three", offer_id, departure_id),
    )
    .await
    .expect("released seat");
    assert_eq!(retry["status"], "pending");
    let duplicate = bookings::create_booking(
        "tourist-three",
        "three@example.test",
        "Three",
        request("three", offer_id, departure_id),
    )
    .await
    .expect("idempotent replay");
    assert_eq!(retry["id"], duplicate["id"]);
    let another = bookings::create_departure(
        &guide,
        DepartureDraft {
            offer_id: offer_id.into(),
            date: departure_day.clone(),
            time: "10:00".into(),
            cutoff_date: cutoff.format("%Y-%m-%d").to_string(),
            cutoff_time: cutoff.format("%H:%M").to_string(),
            minimum_participants: 1,
            maximum_participants: 2,
            price_per_person: "500.00".into(),
            open: true,
        },
    )
    .await;
    assert!(
        another.is_err(),
        "guide cannot run a second tour on the same Philippine day"
    );
    let duplicate_reservation = bookings::create_booking(
        "tourist-three",
        "three@example.test",
        "Three",
        BookingRequest {
            idempotency_key: "another-unique-key-000001".into(),
            ..request("three", offer_id, departure_id)
        },
    )
    .await;
    assert!(
        duplicate_reservation.is_err(),
        "tourist cannot hold the same departure twice"
    );
    let next_day = (Utc::now().with_timezone(&offset) + Duration::days(4))
        .format("%Y-%m-%d")
        .to_string();
    let a = bookings::create_booking(
        "exclusive-one",
        "exclusive-one@example.test",
        "Exclusive One",
        exclusive("one", offer_id, &next_day),
    )
    .await
    .unwrap();
    let b = bookings::create_booking(
        "exclusive-two",
        "exclusive-two@example.test",
        "Exclusive Two",
        exclusive("two", offer_id, &next_day),
    )
    .await
    .unwrap();
    let (first_accept, second_accept) = tokio::join!(
        bookings::change_booking(
            a["id"].as_str().unwrap(),
            &guide,
            "guide",
            BookingAction::Accept {
                payment_required: false
            },
            ""
        ),
        bookings::change_booking(
            b["id"].as_str().unwrap(),
            &guide,
            "guide",
            BookingAction::Accept {
                payment_required: false
            },
            ""
        )
    );
    assert_eq!(
        usize::from(first_accept.is_ok()) + usize::from(second_accept.is_ok()),
        1,
        "one guide can confirm only one exclusive tour per day"
    );
    assert_eq!(
        db.collection::<Document>("guide_availability")
            .count_documents(doc! { "_id": format!("{guide}:{next_day}") })
            .await
            .unwrap(),
        1
    );
    let time_only = bookings::change_departure(
        &guide,
        departure_id,
        DepartureChange {
            action: "reschedule".into(),
            reason: "Trail opens later".into(),
            date: Some(departure_day.clone()),
            time: Some("10:00".into()),
            cutoff_date: Some(cutoff.format("%Y-%m-%d").to_string()),
            cutoff_time: Some(cutoff.format("%H:%M").to_string()),
        },
    )
    .await
    .expect("same-day time change");
    assert_eq!(time_only["time"], "10:00");
    assert_eq!(
        db.collection::<Document>("guide_availability")
            .count_documents(doc! { "_id": format!("{guide}:{departure_day}") })
            .await
            .unwrap(),
        1,
        "same-day time change must retain the guide's date lock"
    );
    assert_eq!(
        db.collection::<Document>("tourist_bookings")
            .count_documents(doc! { "departure_id": departure_id, "time": "10:00" })
            .await
            .unwrap(),
        1,
        "assigned tourists must see the changed time"
    );
    let moved_day = (Utc::now().with_timezone(&offset) + Duration::days(1))
        .format("%Y-%m-%d")
        .to_string();
    let changed = bookings::change_departure(
        &guide,
        departure_id,
        DepartureChange {
            action: "reschedule".into(),
            reason: "Weather forecast".into(),
            date: Some(moved_day.clone()),
            time: Some("09:00".into()),
            cutoff_date: Some(cutoff.format("%Y-%m-%d").to_string()),
            cutoff_time: Some(cutoff.format("%H:%M").to_string()),
        },
    )
    .await
    .expect("reschedule");
    let moved_start = chrono::NaiveDate::parse_from_str(&moved_day, "%Y-%m-%d")
        .unwrap()
        .and_hms_opt(9, 0, 0)
        .unwrap()
        .and_local_timezone(offset)
        .single()
        .unwrap()
        .to_utc();
    let moved_booking = db
        .collection::<Document>("tourist_bookings")
        .find_one(doc! { "_id": retry["id"].as_str().unwrap() })
        .await
        .unwrap()
        .unwrap();
    let moved_hold = db
        .collection::<Document>("seat_holds")
        .find_one(doc! { "_id": retry["id"].as_str().unwrap() })
        .await
        .unwrap()
        .unwrap();
    assert!(
        moved_booking.get_datetime("expires_at").unwrap().timestamp_millis() <= moved_start.timestamp_millis(),
        "rescheduling earlier must cap booking expiration"
    );
    assert!(
        moved_hold.get_datetime("expires_at").unwrap().timestamp_millis() <= moved_start.timestamp_millis(),
        "rescheduling earlier must cap held seat expiration"
    );
    assert_eq!(changed["status"], "rescheduled");
    assert_eq!(
        db.collection::<Document>("guide_availability")
            .count_documents(doc! { "_id": format!("{guide}:{moved_day}") })
            .await
            .unwrap(),
        1
    );
    assert_eq!(
        db.collection::<Document>("tourist_bookings")
            .count_documents(doc! { "_id": retry["id"].as_str().unwrap(), "date": &moved_day })
            .await
            .unwrap(),
        1
    );
    bookings::change_departure(
        &guide,
        departure_id,
        DepartureChange {
            action: "cancel".into(),
            reason: "Unsafe weather".into(),
            date: None,
            time: None,
            cutoff_date: None,
            cutoff_time: None,
        },
    )
    .await
    .expect("cancel departure");
    assert_eq!(
        db.collection::<Document>("guide_availability")
            .count_documents(doc! { "_id": format!("{guide}:{moved_day}") })
            .await
            .unwrap(),
        0
    );
    assert_eq!(
        db.collection::<Document>("tourist_bookings")
            .count_documents(doc! { "_id": retry["id"].as_str().unwrap(), "status": "cancelled" })
            .await
            .unwrap(),
        1
    );
    assert_eq!(
        db.collection::<Document>("tourist_bookings")
            .count_documents(doc! { "departure_id": Bson::String(departure_id.into()), "active_reservation": true })
            .await
            .unwrap(),
        0
    );
    let expiring = bookings::create_departure(
        &guide,
        DepartureDraft {
            offer_id: offer_id.into(),
            date: moved_day,
            time: "10:00".into(),
            cutoff_date: cutoff.format("%Y-%m-%d").to_string(),
            cutoff_time: cutoff.format("%H:%M").to_string(),
            minimum_participants: 1,
            maximum_participants: 1,
            price_per_person: "500.00".into(),
            open: true,
        },
    )
    .await
    .expect("new departure");
    let expiring_id = expiring["id"].as_str().unwrap();
    let pending = bookings::create_booking(
        "expiring-tourist",
        "expire@example.test",
        "Expire",
        request("expire", offer_id, expiring_id),
    )
    .await
    .expect("hold");
    db.collection::<Document>("tourist_bookings").update_one(doc! { "_id": pending["id"].as_str().unwrap() }, doc! { "$set": { "expires_at": mongodb::bson::DateTime::from_millis(Utc::now().timestamp_millis() - 1000) } }).await.unwrap();
    assert_eq!(bookings::expire_due(10).await.unwrap(), 1);
    let released = db
        .collection::<Document>("tour_departures")
        .find_one(doc! { "_id": expiring_id })
        .await
        .unwrap()
        .unwrap();
    assert_eq!(released.get_i32("held_seats").unwrap(), 0);
    assert_eq!(
        db.collection::<Document>("tourist_bookings")
            .count_documents(doc! { "_id": pending["id"].as_str().unwrap(), "status": "expired" })
            .await
            .unwrap(),
        1
    );
    bookings::save_offer(
        &guide,
        OfferDraft {
            experience_slug: experience,
            itinerary_slug: itinerary,
            exclusive_price: "1000.00".into(),
            maximum_participants: 3,
            reservation_fee: "100.00".into(),
            cancellation_policy: "Cancellation allowed until one day before departure.".into(),
            cancellation_cutoff_hours: 24,
            inclusions: String::new(),
            exclusions: String::new(),
        },
    )
    .await
    .expect("fee offer");
    let near_day = (Utc::now().with_timezone(&offset) + Duration::days(2))
        .format("%Y-%m-%d")
        .to_string();
    let near = bookings::create_booking(
        "near-payment",
        "near@example.test",
        "Near",
        exclusive("near", offer_id, &near_day),
    )
    .await
    .expect("near payment request");
    bookings::change_booking(
        near["id"].as_str().unwrap(),
        &guide,
        "guide",
        BookingAction::Accept {
            payment_required: false,
        },
        "",
    )
    .await
    .expect("accept near tour");
    let near_record = db
        .collection::<Document>("tourist_bookings")
        .find_one(doc! { "_id": near["id"].as_str().unwrap() })
        .await
        .unwrap()
        .unwrap();
    let near_start = chrono::NaiveDate::parse_from_str(&near_day, "%Y-%m-%d")
        .unwrap()
        .and_hms_opt(8, 0, 0)
        .unwrap()
        .and_local_timezone(offset)
        .single()
        .unwrap()
        .to_utc();
    assert!(
        near_record.get_datetime("expires_at").unwrap().timestamp_millis() <= near_start.timestamp_millis(),
        "payment verification deadline must not exceed tour start"
    );
    let payment_day = (Utc::now().with_timezone(&offset) + Duration::days(8))
        .format("%Y-%m-%d")
        .to_string();
    let needs_payment = bookings::create_booking(
        "payment-tourist",
        "payment@example.test",
        "Payment",
        exclusive("payment", offer_id, &payment_day),
    )
    .await
    .expect("payment request");
    let accepted = bookings::change_booking(
        needs_payment["id"].as_str().unwrap(),
        &guide,
        "guide",
        BookingAction::Accept {
            payment_required: false,
        },
        "",
    )
    .await
    .expect("accept with fee");
    assert_eq!(accepted["status"], "accepted_awaiting_payment");
    assert_eq!(accepted["payment_status"], "awaiting_verification");
    let confirmed = bookings::change_booking(
        needs_payment["id"].as_str().unwrap(),
        &guide,
        "guide",
        BookingAction::VerifyPayment,
        "Verified externally",
    )
    .await
    .expect("verify payment");
    assert_eq!(confirmed["status"], "confirmed");
    assert_eq!(confirmed["payment_status"], "verified");
    assert!(
        bookings::change_booking(
            needs_payment["id"].as_str().unwrap(),
            "other-tourist",
            "tourist",
            BookingAction::Cancel,
            ""
        )
        .await
        .is_err(),
        "another tourist cannot cancel this booking"
    );
    let blocked_day = (Utc::now().with_timezone(&offset) + Duration::days(9))
        .format("%Y-%m-%d")
        .to_string();
    bookings::set_block(&guide, &blocked_day, true)
        .await
        .expect("block day");
    let blocked_request = bookings::create_booking(
        "blocked-tourist",
        "blocked@example.test",
        "Blocked",
        exclusive("blocked", offer_id, &blocked_day),
    )
    .await;
    assert!(blocked_request.is_err(), "blocked guide days reject private requests");
    bookings::set_block(&guide, &blocked_day, false)
        .await
        .expect("unblock day");
    let draft = bookings::create_departure(
        &guide,
        DepartureDraft {
            offer_id: offer_id.into(),
            date: blocked_day,
            time: "08:00".into(),
            cutoff_date: cutoff.format("%Y-%m-%d").to_string(),
            cutoff_time: cutoff.format("%H:%M").to_string(),
            minimum_participants: 1,
            maximum_participants: 2,
            price_per_person: "500.00".into(),
            open: false,
        },
    )
    .await
    .expect("draft departure");
    let draft_id = draft["id"].as_str().unwrap();
    let future_day = (Utc::now().with_timezone(&offset) + Duration::days(10))
        .format("%Y-%m-%d")
        .to_string();
    bookings::change_departure(
        &guide,
        draft_id,
        DepartureChange {
            action: "reschedule".into(),
            reason: "Move draft".into(),
            date: Some(future_day.clone()),
            time: Some("08:00".into()),
            cutoff_date: Some(cutoff.format("%Y-%m-%d").to_string()),
            cutoff_time: Some(cutoff.format("%H:%M").to_string()),
        },
    )
    .await
    .expect("reschedule draft");
    bookings::change_departure(
        &guide,
        draft_id,
        DepartureChange {
            action: "open".into(),
            reason: String::new(),
            date: None,
            time: None,
            cutoff_date: None,
            cutoff_time: None,
        },
    )
    .await
    .expect("open rescheduled draft");
    assert_eq!(
        db.collection::<Document>("guide_availability")
            .count_documents(doc! { "_id": format!("{guide}:{future_day}"), "tour_id": draft_id })
            .await
            .unwrap(),
        1
    );
    db.drop().await.expect("drop isolated test database");
}
