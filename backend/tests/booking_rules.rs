use app::services::bookings::{
    BookingAction, BookingStatus, capacity_available, itinerary_supports, local_dates, transition,
};

#[test]
fn itinerary_type_limits_bookable_tours() {
    assert!(itinerary_supports("both", "exclusive"));
    assert!(itinerary_supports("both", "joiners"));
    assert!(itinerary_supports("exclusive", "exclusive"));
    assert!(!itinerary_supports("exclusive", "joiners"));
    assert!(itinerary_supports("joiners", "joiners"));
    assert!(!itinerary_supports("joiners", "exclusive"));
    assert!(!itinerary_supports("", "exclusive"));
}

#[test]
fn multi_day_tours_claim_each_philippine_date() {
    assert_eq!(
        local_dates("2026-12-30", 3).unwrap(),
        vec!["2026-12-30", "2026-12-31", "2027-01-01"]
    );
    assert!(local_dates("2026-02-30", 1).is_err());
    assert!(local_dates("2026-12-30", 15).is_err());
}

#[test]
fn holds_and_confirmed_seats_share_one_capacity() {
    assert!(capacity_available(8, 3, 2, 3));
    assert!(!capacity_available(8, 3, 2, 4));
    assert!(!capacity_available(8, 8, 1, 1));
}

#[test]
fn payment_required_never_confirms_on_acceptance() {
    assert_eq!(
        transition(BookingStatus::Pending, BookingAction::Accept { payment_required: true }),
        Some(BookingStatus::AcceptedAwaitingPayment)
    );
    assert_eq!(
        transition(
            BookingStatus::Pending,
            BookingAction::Accept {
                payment_required: false
            }
        ),
        Some(BookingStatus::Confirmed)
    );
    assert_eq!(
        transition(BookingStatus::AcceptedAwaitingPayment, BookingAction::VerifyPayment),
        Some(BookingStatus::Confirmed)
    );
    assert_eq!(transition(BookingStatus::Declined, BookingAction::VerifyPayment), None);
}
