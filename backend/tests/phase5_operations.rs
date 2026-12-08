use app::services::{
    bookings::{self, BookingAction, BookingRequest, DepartureChange, DepartureDraft, OfferDraft},
    mongo, notifications, reports, reviews,
    safety::{self, OperationalIssueDraft, RestrictionDraft},
};
use chrono::{Duration, FixedOffset, Utc};
use mongodb::bson::{DateTime as BsonDateTime, Document, doc};

#[tokio::test]
async fn phase5_completion_reviews_notifications_safety_and_moderation() {
    let app = app::testing::create();
    app.scope(|| async { scenario().await }).await;
}

fn day(offset: FixedOffset, days: i64) -> String {
    (Utc::now().with_timezone(&offset) + Duration::days(days))
        .format("%Y-%m-%d")
        .to_string()
}

async fn scenario() {
    let offset = FixedOffset::east_opt(8 * 3600).unwrap();
    let stamp = mongodb::bson::oid::ObjectId::new().to_hex();
    unsafe {
        std::env::set_var("MONGODB_DATABASE", format!("impa_phase5_test_{stamp}"));
        std::env::set_var("BOOKING_PENDING_HOURS", "168");
        std::env::set_var("BOOKING_PAYMENT_HOURS", "168");
    }
    let db = mongo::database().await.expect("replica set database");
    let guide = format!("guide-{stamp}");
    let other_guide = format!("other-{stamp}");
    let experience = format!("exp-{stamp}");
    let destination = format!("dest-{stamp}");
    let itinerary = format!("itin-{stamp}");

    db.collection::<Document>("users")
        .insert_one(doc! { "id": &guide, "role": "guide", "status": "active", "email": "g5@example.test", "email_verified_at": "verified" })
        .await
        .unwrap();
    db.collection::<Document>("guide_profiles")
        .insert_one(doc! { "user_id": &guide, "slug": &guide, "name": "Guide Five", "published": true, "approved": true, "status": "active" })
        .await
        .unwrap();
    db.collection::<Document>("destinations")
        .insert_one(doc! { "slug": &destination, "title": "Test Falls", "published": true })
        .await
        .unwrap();
    db.collection::<Document>("experiences")
        .insert_one(
            doc! { "slug": &experience, "title": "Falls Trek", "destination_slug": &destination, "published": true },
        )
        .await
        .unwrap();
    db.collection::<Document>("itineraries")
        .insert_one(doc! { "slug": &itinerary, "guide_id": &guide, "experience_slug": &experience, "title": "Falls Plan", "tour_type": "both", "published": true, "version": 1, "meeting_point": "Plaza", "activities": [{ "day": 1, "time": "06:00", "title": "Trek", "details": "Walk" }] })
        .await
        .unwrap();
    let offer = bookings::save_offer(
        &guide,
        OfferDraft {
            experience_slug: experience.clone(),
            itinerary_slug: itinerary.clone(),
            exclusive_price: "2000.00".into(),
            maximum_participants: 6,
            reservation_fee: "0".into(),
            cancellation_policy: "Cancel at least 24 hours before departure.".into(),
            cancellation_cutoff_hours: 24,
            inclusions: String::new(),
            exclusions: String::new(),
        },
    )
    .await
    .expect("offer");
    let offer_id = offer["id"].as_str().unwrap();

    // Exclusive booking confirmed without a fee.
    let created = bookings::create_booking(
        "tourist-p5",
        "p5@example.test",
        "Pia Reyes",
        BookingRequest {
            offer_id: offer_id.into(),
            tour_type: "exclusive".into(),
            date: Some(day(offset, 5)),
            departure_id: None,
            participants: 2,
            transportation: "own".into(),
            pickup_location: String::new(),
            special_requests: String::new(),
            terms_accepted: true,
            idempotency_key: "phase5-exclusive-key-12345".into(),
        },
    )
    .await
    .expect("booking");
    let booking_id = created["id"].as_str().unwrap().to_owned();
    let confirmed = bookings::change_booking(
        &booking_id,
        &guide,
        "guide",
        BookingAction::Accept {
            payment_required: false,
        },
        "",
    )
    .await
    .expect("accept");
    assert_eq!(confirmed["status"], "confirmed");

    // Reviews are impossible before completion.
    assert!(
        reviews::submit_review("tourist-p5", "Pia Reyes", &booking_id, 5, "Wonderful guide and trail.")
            .await
            .is_err(),
        "a confirmed (not completed) booking is not review-eligible"
    );
    // Completion is blocked before the scheduled activity.
    assert!(
        bookings::change_booking(&booking_id, &guide, "guide", BookingAction::Complete, "")
            .await
            .is_err(),
        "a future tour cannot be completed"
    );

    // Simulate the schedule passing inside the isolated test database only.
    let yesterday = day(offset, -1);
    db.collection::<Document>("tourist_bookings")
        .update_one(
            doc! { "_id": &booking_id },
            doc! { "$set": { "date": &yesterday, "time": "06:00", "dates": [&yesterday] } },
        )
        .await
        .unwrap();

    // Authorization: another guide and the tourist cannot complete the booking.
    assert!(
        bookings::change_booking(&booking_id, &other_guide, "guide", BookingAction::Complete, "")
            .await
            .is_err()
    );
    assert!(
        bookings::change_booking(&booking_id, "tourist-p5", "tourist", BookingAction::Complete, "")
            .await
            .is_err()
    );

    let completed = bookings::change_booking(
        &booking_id,
        &guide,
        "guide",
        BookingAction::Complete,
        "Tour finished safely",
    )
    .await
    .expect("complete");
    assert_eq!(completed["status"], "completed");
    assert_eq!(
        db.collection::<Document>("tour_completions")
            .count_documents(doc! { "_id": &booking_id })
            .await
            .unwrap(),
        1
    );
    assert!(
        bookings::change_booking(&booking_id, &guide, "guide", BookingAction::Complete, "")
            .await
            .is_err(),
        "completion cannot be repeated"
    );
    assert_eq!(
        db.collection::<Document>("booking_status_history")
            .count_documents(doc! { "booking_id": &booking_id, "to": "completed" })
            .await
            .unwrap(),
        1
    );

    // The tourist is notified in-app; mark-all-read clears the unread count.
    assert!(notifications::unread_count_for_user("tourist-p5").await.unwrap() >= 1);
    assert!(notifications::mark_all_read("tourist-p5").await.unwrap() >= 1);
    assert_eq!(notifications::unread_count_for_user("tourist-p5").await.unwrap(), 0);
    assert_eq!(
        notifications::unread_count_for_user("someone-else").await.unwrap(),
        0,
        "notifications are scoped to their recipient"
    );

    // Review validation and ownership.
    assert!(
        reviews::submit_review("tourist-p5", "Pia Reyes", &booking_id, 6, "Wonderful guide and trail.")
            .await
            .is_err()
    );
    assert!(
        reviews::submit_review("tourist-p5", "Pia Reyes", &booking_id, 0, "Wonderful guide and trail.")
            .await
            .is_err()
    );
    assert!(
        reviews::submit_review("tourist-p5", "Pia Reyes", &booking_id, 5, "short")
            .await
            .is_err()
    );
    assert!(
        reviews::submit_review("intruder", "Eve Hacker", &booking_id, 5, "Wonderful guide and trail.")
            .await
            .is_err(),
        "only the booking owner may review"
    );
    assert!(
        reviews::submit_review(&guide, "Guide Five", &booking_id, 5, "Wonderful guide and trail.")
            .await
            .is_err(),
        "a guide cannot create a tourist review"
    );

    let review = reviews::submit_review("tourist-p5", "Pia Reyes", &booking_id, 4, "Wonderful guide and trail.")
        .await
        .expect("review");
    let review_id = review["id"].as_str().unwrap().to_owned();
    assert_eq!(review["tourist_name"], "Pia", "only the first name is public");
    assert!(
        reviews::submit_review(
            "tourist-p5",
            "Pia Reyes",
            &booking_id,
            5,
            "A second review attempt here."
        )
        .await
        .is_err(),
        "duplicate reviews for one booking are rejected"
    );

    let summary = reviews::guide_rating_summary(&guide).await.unwrap();
    assert_eq!(summary["average_rating"], 4.0);
    assert_eq!(summary["review_count"], 1);

    // Editing: owner only, bounded by the configured window and edit count.
    assert!(
        reviews::update_review("intruder", &review_id, 1, "Trying to rewrite this review.")
            .await
            .is_err()
    );
    let edited = reviews::update_review("tourist-p5", &review_id, 5, "Even better on reflection, thank you.")
        .await
        .expect("edit");
    assert_eq!(edited["rating"], 5);
    assert_eq!(edited["edit_count"], 1);
    assert_eq!(
        reviews::guide_rating_summary(&guide).await.unwrap()["average_rating"],
        5.0
    );
    db.collection::<Document>("reviews")
        .update_one(
            doc! { "_id": &review_id },
            doc! { "$set": { "editable_until": BsonDateTime::from_millis(Utc::now().timestamp_millis() - 1000) } },
        )
        .await
        .unwrap();
    assert!(
        reviews::update_review("tourist-p5", &review_id, 3, "Edit after the window closed.")
            .await
            .is_err(),
        "edits after the window are rejected"
    );

    // Public reviews only contain published, verified reviews.
    let listed = app::services::public_catalog::verified_reviews_for(&guide)
        .await
        .unwrap();
    assert_eq!(listed.len(), 1);
    assert!(
        listed[0].get("tourist_id").is_none(),
        "no tourist identifiers are public"
    );

    // Review report -> admin hides the review -> rating recalculated from approved reviews only.
    let report = reviews::report_review(
        "reader-1",
        "Rae Reader",
        &review_id,
        "This review contains abusive content.",
    )
    .await
    .expect("report review");
    assert_eq!(report["target_type"], "review");
    assert!(
        reviews::report_review("reader-1", "Rae Reader", &review_id, "Reporting the same review again.")
            .await
            .is_err(),
        "one report per reporter per review"
    );
    let report_id = report["id"].as_str().unwrap().to_owned();
    assert!(
        reports::moderate_report(
            "admin-1",
            &report_id,
            "resolved",
            "photo_removed",
            "Wrong action for this target."
        )
        .await
        .is_err(),
        "moderation actions must match the reported target"
    );
    let moderated = reports::moderate_report(
        "admin-1",
        &report_id,
        "resolved",
        "review_hidden",
        "Content violated review standards.",
    )
    .await
    .expect("moderate");
    assert_eq!(moderated["resolution_history"].as_array().unwrap().len(), 1);
    assert_eq!(reviews::guide_rating_summary(&guide).await.unwrap()["review_count"], 0);
    assert!(
        app::services::public_catalog::verified_reviews_for(&guide)
            .await
            .unwrap()
            .is_empty()
    );
    // Moderation never changes the booking itself.
    let after = db
        .collection::<Document>("tourist_bookings")
        .find_one(doc! { "_id": &booking_id })
        .await
        .unwrap()
        .unwrap();
    assert_eq!(after.get_str("status").unwrap(), "completed");

    // Joiners departure completion updates the departure and its confirmed bookings.
    let cutoff = Utc::now().with_timezone(&offset) + Duration::hours(1);
    let departure = bookings::create_departure(
        &guide,
        DepartureDraft {
            offer_id: offer_id.into(),
            date: day(offset, 3),
            time: "08:00".into(),
            cutoff_date: cutoff.format("%Y-%m-%d").to_string(),
            cutoff_time: cutoff.format("%H:%M").to_string(),
            minimum_participants: 1,
            maximum_participants: 4,
            price_per_person: "500.00".into(),
            open: true,
        },
    )
    .await
    .expect("departure");
    let departure_id = departure["id"].as_str().unwrap().to_owned();
    let joiner = bookings::create_booking(
        "tourist-j5",
        "j5@example.test",
        "Jun Cruz",
        BookingRequest {
            offer_id: offer_id.into(),
            tour_type: "joiners".into(),
            date: None,
            departure_id: Some(departure_id.clone()),
            participants: 2,
            transportation: "own".into(),
            pickup_location: String::new(),
            special_requests: String::new(),
            terms_accepted: true,
            idempotency_key: "phase5-joiners-key-123456".into(),
        },
    )
    .await
    .expect("joiner booking");
    let joiner_id = joiner["id"].as_str().unwrap().to_owned();
    bookings::change_booking(
        &joiner_id,
        &guide,
        "guide",
        BookingAction::Accept {
            payment_required: false,
        },
        "",
    )
    .await
    .expect("accept joiner");
    assert!(
        bookings::change_departure(
            &guide,
            &departure_id,
            DepartureChange {
                action: "complete".into(),
                reason: String::new(),
                date: None,
                time: None,
                cutoff_date: None,
                cutoff_time: None
            },
        )
        .await
        .is_err(),
        "a future departure cannot be completed"
    );
    db.collection::<Document>("tour_departures")
        .update_one(
            doc! { "_id": &departure_id },
            doc! { "$set": { "start_at": BsonDateTime::from_millis(Utc::now().timestamp_millis() - 3_600_000) } },
        )
        .await
        .unwrap();
    let finished = bookings::change_departure(
        &guide,
        &departure_id,
        DepartureChange {
            action: "complete".into(),
            reason: "Group finished".into(),
            date: None,
            time: None,
            cutoff_date: None,
            cutoff_time: None,
        },
    )
    .await
    .expect("complete departure");
    assert_eq!(finished["status"], "completed");
    let joiner_after = db
        .collection::<Document>("tourist_bookings")
        .find_one(doc! { "_id": &joiner_id })
        .await
        .unwrap()
        .unwrap();
    assert_eq!(joiner_after.get_str("status").unwrap(), "completed");
    assert!(
        reviews::submit_review(
            "tourist-j5",
            "Jun Cruz",
            &joiner_id,
            5,
            "Great group tour, well organized."
        )
        .await
        .is_ok(),
        "a completed Joiners booking becomes review-eligible"
    );

    // Safety restrictions: unknown destinations fail, closures close the listing and notify bookings.
    let draft = |slug: &str, severity: &str| RestrictionDraft {
        destination_slug: slug.into(),
        severity: severity.into(),
        title: "Trail closed after landslide".into(),
        details: "Access road is blocked until further notice.".into(),
        access_requirements: String::new(),
        emergency_contact: String::new(),
        active: true,
    };
    assert!(
        safety::publish_destination_restriction("admin-1", draft("missing-place", "closure"))
            .await
            .is_err()
    );
    assert!(
        safety::publish_destination_restriction("admin-1", draft(&destination, "catastrophe"))
            .await
            .is_err()
    );
    let advisory = safety::publish_destination_restriction("admin-1", draft(&destination, "advisory"))
        .await
        .expect("advisory");
    assert_eq!(
        safety::public_advisories_for_destination(&destination)
            .await
            .unwrap()
            .len(),
        1
    );
    assert_eq!(advisory["severity"], "advisory");
    let closure = safety::publish_destination_restriction("admin-1", draft(&destination, "closure"))
        .await
        .expect("closure");
    let destination_doc = db
        .collection::<Document>("destinations")
        .find_one(doc! { "slug": &destination })
        .await
        .unwrap()
        .unwrap();
    assert_eq!(destination_doc.get_bool("closed").unwrap(), true);
    safety::set_restriction_active("admin-1", closure["id"].as_str().unwrap(), false)
        .await
        .expect("reopen");
    let destination_doc = db
        .collection::<Document>("destinations")
        .find_one(doc! { "slug": &destination })
        .await
        .unwrap()
        .unwrap();
    assert_eq!(destination_doc.get_bool("closed").unwrap(), false);

    // Operational issues are limited to the guide's own bookings and departures.
    let issue = |target: &str| OperationalIssueDraft {
        target_kind: "booking".into(),
        target_id: target.into(),
        issue_type: "weather_disruption".into(),
        summary: "Heavy rain forecast".into(),
        details: "River crossing may be unsafe on the tour day.".into(),
        notify_tourists: true,
    };
    assert!(
        safety::report_operational_issue(&other_guide, issue(&booking_id))
            .await
            .is_err(),
        "cross-guide isolation"
    );
    let recorded = safety::report_operational_issue(&guide, issue(&booking_id))
        .await
        .expect("operational issue");
    assert_eq!(recorded["notified_count"], 1);
    assert_eq!(safety::list_guide_operational_issues(&guide).await.unwrap().len(), 1);
    assert!(
        safety::list_guide_operational_issues(&other_guide)
            .await
            .unwrap()
            .is_empty()
    );

    db.drop().await.unwrap();
}
