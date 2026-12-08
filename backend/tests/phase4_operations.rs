use app::services::{
    booking_operations::{
        self, GuidePaymentDecision, GuidePolicyDraft, RefundResolutionDraft, RescheduleProposalDraft,
        TouristPaymentReport, TransferRequestDraft, TransportConfirmationDraft, TransportOptionDraft,
        derive_external_payment_status, transport_fee_for_booking,
    },
    bookings::{self, BookingAction, BookingRequest, OfferDraft},
    mongo, reports,
};
use chrono::{Duration, FixedOffset, Utc};
use mongodb::bson::{Document, doc};

#[test]
fn payment_status_derivation_and_transport_fee_math_are_exact() {
    assert_eq!(
        derive_external_payment_status(500_000, 50_000, 0, false, false),
        "unpaid"
    );
    assert_eq!(
        derive_external_payment_status(500_000, 50_000, 0, true, false),
        "awaiting_guide_verification"
    );
    assert_eq!(
        derive_external_payment_status(500_000, 50_000, 0, false, true),
        "disputed"
    );
    assert_eq!(
        derive_external_payment_status(500_000, 50_000, 50_000, false, false),
        "reservation_paid"
    );
    assert_eq!(
        derive_external_payment_status(500_000, 50_000, 120_000, false, false),
        "partially_paid"
    );
    assert_eq!(
        derive_external_payment_status(500_000, 50_000, 500_000, false, false),
        "fully_paid"
    );
    assert_eq!(
        transport_fee_for_booking(150_000, "4x4", "exclusive", false, 4),
        Some(150_000)
    );
    assert_eq!(
        transport_fee_for_booking(25_000, "van", "joiners", true, 3),
        Some(75_000)
    );
    assert_eq!(
        transport_fee_for_booking(150_000, "own", "exclusive", false, 4),
        Some(0)
    );
}

#[tokio::test]
async fn phase4_policies_transport_payments_rescheduling_transfers_refunds_and_reports() {
    let app = app::testing::create();
    app.scope(|| async { run_phase4_scenario().await }).await;
}

async fn run_phase4_scenario() {
    let offset = FixedOffset::east_opt(8 * 3600).unwrap();
    let stamp = mongodb::bson::oid::ObjectId::new().to_hex();
    let database = format!("impa_phase4_test_{stamp}");
    unsafe {
        std::env::set_var("MONGODB_DATABASE", &database);
        std::env::set_var("BOOKING_PENDING_HOURS", "168");
        std::env::set_var("BOOKING_PAYMENT_HOURS", "168");
    }

    let db = mongo::database().await.expect("replica set database");
    let guide = format!("guide-{stamp}");
    let other_guide = format!("other-guide-{stamp}");
    let experience = format!("exp-{stamp}");
    let destination = format!("dest-{stamp}");
    let itinerary = format!("itin-{stamp}");
    let day_one = (Utc::now().with_timezone(&offset) + Duration::days(5))
        .format("%Y-%m-%d")
        .to_string();
    let day_rescheduled = (Utc::now().with_timezone(&offset) + Duration::days(7))
        .format("%Y-%m-%d")
        .to_string();
    let today = Utc::now().with_timezone(&offset).format("%Y-%m-%d").to_string();

    db.collection::<Document>("users")
        .insert_one(doc! { "id": &guide, "role": "guide", "status": "active", "email": "guide4@example.test", "email_verified_at": "verified" })
        .await
        .unwrap();
    db.collection::<Document>("guide_profiles")
        .insert_one(doc! { "user_id": &guide, "slug": &guide, "name": "Guide Four", "published": true, "approved": true, "status": "active" })
        .await
        .unwrap();
    db.collection::<Document>("destinations")
        .insert_one(doc! { "slug": &destination, "published": true })
        .await
        .unwrap();
    db.collection::<Document>("experiences")
        .insert_one(doc! { "slug": &experience, "title": "Ridge Expedition", "destination_slug": &destination, "published": true })
        .await
        .unwrap();
    db.collection::<Document>("itineraries")
        .insert_one(doc! { "slug": &itinerary, "guide_id": &guide, "experience_slug": &experience, "title": "Ridge Plan", "tour_type": "both", "published": true, "version": 1, "meeting_point": "Municipal Plaza", "activities": [{ "day": 1, "time": "06:00", "title": "Ascent", "details": "Trail trek" }] })
        .await
        .unwrap();

    // Reject unsafe Messenger URLs on policy save
    assert!(
        booking_operations::save_guide_policy(
            &guide,
            GuidePolicyDraft {
                reservation_fee_required: true,
                default_reservation_fee: "500.00".into(),
                accepted_payment_methods: "GCash, Bank Transfer".into(),
                payment_deadline_hours: 48,
                balance_settlement_terms: "Pay remaining balance on tour date.".into(),
                cancellation_deadline_hours: 24,
                cancellation_policy: "Cancel at least 24 hours before departure under disclosed terms.".into(),
                refund_conditions: "Direct external refund according to disclosed guide policy.".into(),
                rescheduling_conditions: "Subject to mutual agreement and guide availability.".into(),
                participant_transfer_allowed: true,
                participant_transfer_policy: "Allowed up to tour date with guide approval.".into(),
                no_show_policy: "Guide-reported no-shows may be disputed by tourist.".into(),
                additional_instructions: "Bring trail shoes.".into(),
                payment_instructions: "GCash 0917-000-0000 (Guide Four).".into(),
                messenger_url: "https://evil.example/phish".into(),
            },
        )
        .await
        .is_err(),
        "unsafe messenger URL must be rejected"
    );

    // Save valid Version 1 policy
    let saved_policy = booking_operations::save_guide_policy(
        &guide,
        GuidePolicyDraft {
            reservation_fee_required: true,
            default_reservation_fee: "500.00".into(),
            accepted_payment_methods: "GCash, Bank Transfer".into(),
            payment_deadline_hours: 48,
            balance_settlement_terms: "Pay remaining balance on tour date.".into(),
            cancellation_deadline_hours: 24,
            cancellation_policy: "Cancel at least 24 hours before departure under disclosed terms.".into(),
            refund_conditions: "Direct external refund according to disclosed guide policy.".into(),
            rescheduling_conditions: "Subject to mutual agreement and guide availability.".into(),
            participant_transfer_allowed: true,
            participant_transfer_policy: "Allowed up to tour date with guide approval.".into(),
            no_show_policy: "Guide-reported no-shows may be disputed by tourist.".into(),
            additional_instructions: "Bring trail shoes.".into(),
            payment_instructions: "GCash 0917-000-0000 (Guide Four).".into(),
            messenger_url: "https://m.me/guidefour".into(),
        },
    )
    .await
    .expect("save v1 policy");
    assert_eq!(saved_policy["version"], 1);

    // Configure transportation options (4x4 capacity 4, fee 1500.00; van unavailable)
    booking_operations::save_guide_transportation(
        &guide,
        vec![
            TransportOptionDraft {
                mode: "4x4".into(),
                available: true,
                fee: "1500.00".into(),
                capacity: 4,
                pickup_location_note: "Town proper".into(),
                meeting_point: "Tourism Center".into(),
                pickup_time: "05:30".into(),
                instructions: "Off-road pickup".into(),
                shared_for_joiners: false,
            },
            TransportOptionDraft {
                mode: "van".into(),
                available: false,
                fee: "2000.00".into(),
                capacity: 10,
                pickup_location_note: String::new(),
                meeting_point: String::new(),
                pickup_time: String::new(),
                instructions: String::new(),
                shared_for_joiners: false,
            },
        ],
    )
    .await
    .expect("save transport");

    let offer = bookings::save_offer(
        &guide,
        OfferDraft {
            experience_slug: experience.clone(),
            itinerary_slug: itinerary.clone(),
            exclusive_price: "3000.00".into(),
            maximum_participants: 6,
            reservation_fee: "500.00".into(),
            cancellation_policy: "Cancel at least 24 hours before departure under disclosed terms.".into(),
            cancellation_cutoff_hours: 24,
            inclusions: "Guide".into(),
            exclusions: "Meals".into(),
        },
    )
    .await
    .expect("save offer");
    let offer_id = offer["id"].as_str().unwrap();

    // Public booking options must NEVER expose private payment_instructions
    let public_opts = bookings::options(&experience, Some(&guide)).await.expect("options");
    assert!(
        public_opts["offers"][0]["booking_policy"]
            .get("payment_instructions")
            .is_none()
    );

    // Unavailable transport ("van") and exceeding vehicle capacity (5 > 4 on 4x4) must fail
    assert!(
        bookings::create_booking(
            "tourist-1",
            "t1@example.test",
            "Tourist One",
            BookingRequest {
                offer_id: offer_id.into(),
                tour_type: "exclusive".into(),
                date: Some(day_one.clone()),
                departure_id: None,
                participants: 2,
                transportation: "van".into(),
                pickup_location: "Hotel".into(),
                special_requests: String::new(),
                terms_accepted: true,
                idempotency_key: "unavail-transport-key-12345".into(),
            },
        )
        .await
        .is_err()
    );
    assert!(
        bookings::create_booking(
            "tourist-1",
            "t1@example.test",
            "Tourist One",
            BookingRequest {
                offer_id: offer_id.into(),
                tour_type: "exclusive".into(),
                date: Some(day_one.clone()),
                departure_id: None,
                participants: 5,
                transportation: "4x4".into(),
                pickup_location: "Hotel".into(),
                special_requests: String::new(),
                terms_accepted: true,
                idempotency_key: "over-cap-transport-key-12345".into(),
            },
        )
        .await
        .is_err()
    );

    // Valid booking with 4x4 transport creates exact itemized quotation (3000 + 1500 = 4500 PHP = 450_000 cents)
    let created = bookings::create_booking(
        "tourist-1",
        "t1@example.test",
        "Tourist One",
        BookingRequest {
            offer_id: offer_id.into(),
            tour_type: "exclusive".into(),
            date: Some(day_one.clone()),
            departure_id: None,
            participants: 3,
            transportation: "4x4".into(),
            pickup_location: "Poblacion Inn".into(),
            special_requests: String::new(),
            terms_accepted: true,
            idempotency_key: "valid-phase4-booking-12345".into(),
        },
    )
    .await
    .expect("create booking");
    let booking_id = created["id"].as_str().unwrap().to_owned();
    assert_eq!(created["base_price_cents"], 300_000);
    assert_eq!(created["transportation_fee_cents"], 150_000);
    assert_eq!(created["total_price_cents"], 450_000);
    assert_eq!(created["reservation_fee_cents"], 50_000);
    assert_eq!(created["transportation_arrangement"]["status"], "requested");
    assert_eq!(created["transportation_arrangement"]["confirmed_by_guide"], false);

    // Before acceptance, tourist view must not expose private payment_instructions
    let pre_accept_list = bookings::list_bookings("tourist-1", "tourist").await.unwrap();
    assert!(pre_accept_list[0].get("payment_instructions").is_none());

    // Guide accepts -> status becomes accepted_awaiting_payment (NOT confirmed!)
    let accepted = bookings::change_booking(
        &booking_id,
        &guide,
        "guide",
        BookingAction::Accept { payment_required: true },
        "",
    )
    .await
    .expect("accept");
    assert_eq!(accepted["status"], "accepted_awaiting_payment");

    // Guide updates policy to Version 2 -> existing booking MUST retain Version 1 policy_snapshot!
    let v2 = booking_operations::save_guide_policy(
        &guide,
        GuidePolicyDraft {
            reservation_fee_required: true,
            default_reservation_fee: "900.00".into(),
            accepted_payment_methods: "Bank Transfer Only".into(),
            payment_deadline_hours: 24,
            balance_settlement_terms: "Pay 3 days prior.".into(),
            cancellation_deadline_hours: 72,
            cancellation_policy: "Updated policy version two text for future bookings only.".into(),
            refund_conditions: "Updated v2 refund terms.".into(),
            rescheduling_conditions: "Updated v2 reschedule terms.".into(),
            participant_transfer_allowed: false,
            participant_transfer_policy: String::new(),
            no_show_policy: "Updated v2 no-show.".into(),
            additional_instructions: String::new(),
            payment_instructions: "Updated Bank Acct 1234.".into(),
            messenger_url: "https://m.me/guidefour".into(),
        },
    )
    .await
    .expect("save v2 policy");
    assert_eq!(v2["version"], 2);

    let after_accept_list = bookings::list_bookings("tourist-1", "tourist").await.unwrap();
    assert_eq!(after_accept_list[0]["policy_snapshot"]["version"], 1);
    assert_eq!(
        after_accept_list[0]["policy_snapshot"]["participant_transfer_allowed"],
        true
    );
    assert_eq!(after_accept_list[0]["payment_instructions"], "Updated Bank Acct 1234.");

    // Tourist reports payment -> awaiting_guide_verification, booking STILL accepted_awaiting_payment
    let reported = booking_operations::report_tourist_payment(
        "tourist-1",
        &booking_id,
        TouristPaymentReport {
            amount: "500.00".into(),
            payment_date: today.clone(),
            payment_method: "GCash".into(),
            payment_reference: "REF12345".into(),
            payment_type: "reservation_fee".into(),
            remarks: "Sent receipt on Messenger".into(),
        },
    )
    .await
    .expect("report payment");
    assert_eq!(reported["status"], "accepted_awaiting_payment");
    assert_eq!(reported["external_payment_status"], "awaiting_guide_verification");
    let pay_id = reported["external_payments"][0]["id"].as_str().unwrap().to_owned();

    // Cross-guide isolation: another guide cannot verify payment
    assert!(
        booking_operations::record_guide_payment(
            &other_guide,
            &booking_id,
            GuidePaymentDecision {
                payment_id: Some(pay_id.clone()),
                amount: None,
                payment_date: None,
                payment_method: None,
                payment_reference: None,
                payment_type: None,
                verification_status: "verified".into(),
                remarks: String::new(),
            },
        )
        .await
        .is_err()
    );

    // Guide disputes payment first -> status stays accepted_awaiting_payment, external_payment_status becomes disputed
    let disputed = booking_operations::record_guide_payment(
        &guide,
        &booking_id,
        GuidePaymentDecision {
            payment_id: Some(pay_id.clone()),
            amount: None,
            payment_date: None,
            payment_method: None,
            payment_reference: None,
            payment_type: None,
            verification_status: "disputed".into(),
            remarks: "Reference number did not match".into(),
        },
    )
    .await
    .expect("dispute payment");
    assert_eq!(disputed["status"], "accepted_awaiting_payment");
    assert_eq!(disputed["external_payment_status"], "disputed");

    // Guide verifies payment -> booking confirms, external_payment_status = reservation_paid, remaining = 4000.00 (400_000)
    let verified = booking_operations::record_guide_payment(
        &guide,
        &booking_id,
        GuidePaymentDecision {
            payment_id: Some(pay_id),
            amount: None,
            payment_date: None,
            payment_method: None,
            payment_reference: None,
            payment_type: None,
            verification_status: "verified".into(),
            remarks: "Verified after corrected receipt".into(),
        },
    )
    .await
    .expect("verify payment");
    assert_eq!(verified["status"], "confirmed");
    assert_eq!(verified["external_payment_status"], "reservation_paid");
    assert_eq!(verified["verified_paid_cents"], 50_000);
    assert_eq!(verified["remaining_balance_cents"], 400_000);

    // Guide confirms transportation & pickup arrangement
    let transport_confirmed = booking_operations::confirm_booking_transportation(
        &guide,
        &booking_id,
        TransportConfirmationDraft {
            confirmed: true,
            pickup_location: "Poblacion Inn Lobby".into(),
            designated_meeting_point: "Impasug-ong Tourism Center".into(),
            pickup_time: "05:15".into(),
            instructions: "Look for green 4x4".into(),
            additional_charges: Some("200.00".into()),
            additional_charges_note: Some("Extra gear haul".into()),
        },
    )
    .await
    .expect("confirm transport");
    assert_eq!(transport_confirmed["transportation_arrangement"]["status"], "confirmed");
    assert_eq!(transport_confirmed["total_price_cents"], 470_000);
    assert_eq!(transport_confirmed["remaining_balance_cents"], 420_000);

    // Participant transfer (allowed because frozen v1 policy had participant_transfer_allowed = true, even though v2 set false!)
    let transfer_req = booking_operations::request_transfer(
        "tourist-1",
        &booking_id,
        TransferRequestDraft {
            replacement_name: "Maria Santos".into(),
            replacement_email: "maria@example.test".into(),
            replacement_phone: "0917 555 1234".into(),
            notes: "Transferring my slot".into(),
        },
    )
    .await
    .expect("request transfer");
    assert!(transfer_req["pending_transfer"].is_object());

    let transfer_approved = booking_operations::decide_transfer(&guide, &booking_id, "approve", "Approved")
        .await
        .expect("approve transfer");
    assert_eq!(transfer_approved["participant_info"]["primary_name"], "Maria Santos");
    assert_eq!(transfer_approved["participants"], 3);

    // Rescheduling proposal -> tourist accepts -> calendar lock moves atomically from day_one to day_rescheduled
    let proposed = booking_operations::propose_reschedule(
        &guide,
        &booking_id,
        RescheduleProposalDraft {
            proposed_date: day_rescheduled.clone(),
            proposed_time: "06:30".into(),
            reason: "Heavy rain forecast".into(),
            meeting_point: "Tourism Center".into(),
            transportation_note: "Same 4x4".into(),
            itinerary_note: "30 mins later start".into(),
        },
    )
    .await
    .expect("propose reschedule");
    assert!(proposed["reschedule_proposal"].is_object());

    let rescheduled = booking_operations::respond_reschedule("tourist-1", &booking_id, "accept", "Works for us")
        .await
        .expect("accept reschedule");
    assert_eq!(rescheduled["date"], day_rescheduled);
    assert_eq!(rescheduled["original_date"], day_one);
    assert_eq!(
        db.collection::<Document>("guide_availability")
            .count_documents(doc! { "_id": format!("{guide}:{day_one}") })
            .await
            .unwrap(),
        0
    );
    assert_eq!(
        db.collection::<Document>("guide_availability")
            .count_documents(doc! { "_id": format!("{guide}:{day_rescheduled}") })
            .await
            .unwrap(),
        1
    );

    // Guide records no-show & tourist disputes it
    let no_show =
        booking_operations::report_no_show(&guide, &booking_id, &today, "3 pax", "Did not arrive at meeting point")
            .await
            .expect("report no show");
    assert_eq!(no_show["no_show_record"]["status"], "reported_by_guide");
    let disputed_ns =
        booking_operations::dispute_no_show("tourist-1", &booking_id, "We arrived at 06:20 and messaged guide")
            .await
            .expect("dispute no show");
    assert_eq!(disputed_ns["no_show_record"]["status"], "disputed_by_tourist");

    // Weather cancellation by guide -> releases day lock & requires refund resolution
    let cancelled = booking_operations::cancel_booking_detailed(
        &booking_id,
        &guide,
        "guide",
        "weather",
        "Typhoon signal raised over Bukidnon",
    )
    .await
    .expect("weather cancel");
    assert_eq!(cancelled["status"], "cancelled");
    assert_eq!(cancelled["refund_resolution"]["status"], "resolution_required");

    let refund_updated = booking_operations::update_refund_resolution(
        &guide,
        &booking_id,
        RefundResolutionDraft {
            status: "refund_reported_completed".into(),
            reported_amount: "500.00".into(),
            reported_date: today.clone(),
            notes: "Sent full reservation fee back via GCash".into(),
        },
    )
    .await
    .expect("update refund");
    assert_eq!(
        refund_updated["refund_resolution"]["status"],
        "refund_reported_completed"
    );

    let refund_ack = booking_operations::respond_refund_resolution("tourist-1", &booking_id, "acknowledge", "")
        .await
        .expect("ack refund");
    assert_eq!(refund_ack["refund_resolution"]["tourist_acknowledged"], true);

    // Tourist submits complaint report & Admin moderates without altering booking records
    let report = reports::submit_booking_report(
        "tourist-1",
        "Tourist One",
        &booking_id,
        "disputed_cancellation_charge",
        "Question about weather cancellation terms",
        "Requesting moderator review of disclosed policy wording.",
    )
    .await
    .expect("submit report");
    let report_id = report["id"].as_str().unwrap();

    assert!(
        reports::submit_booking_report(
            "tourist-1",
            "Tourist One",
            &booking_id,
            "disputed_cancellation_charge",
            "Duplicate open report",
            "Should be rejected while open.",
        )
        .await
        .is_err(),
        "duplicate open report for same booking and category must be prevented"
    );

    let moderated = reports::moderate_report(
        "admin-1",
        report_id,
        "resolved",
        "note_recorded",
        "Reviewed complaint evidence; full reservation fee refund was already acknowledged.",
    )
    .await
    .expect("moderate report");
    assert_eq!(moderated["status"], "resolved");

    // Clean up isolated test database
    db.drop().await.unwrap();
}
