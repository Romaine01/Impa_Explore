use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_cannot_manage_bookings_or_guide_calendar(app: Application) {
    app.get("/api/v1/tourist/bookings")
        .header("Accept", "application/json")
        .await
        .assert_unauthorized();
    app.get("/api/v1/guide/bookings")
        .header("Accept", "application/json")
        .await
        .assert_unauthorized();
    app.get("/api/v1/guide/offers")
        .header("Accept", "application/json")
        .await
        .assert_unauthorized();
    app.get("/api/v1/guide/calendar/2026-12")
        .header("Accept", "application/json")
        .await
        .assert_unauthorized();
    app.get("/api/v1/guide/booking-policy")
        .header("Accept", "application/json")
        .await
        .assert_unauthorized();
    app.get("/api/v1/guide/transportation")
        .header("Accept", "application/json")
        .await
        .assert_unauthorized();
    app.get("/api/v1/tourist/reports")
        .header("Accept", "application/json")
        .await
        .assert_unauthorized();
    app.get("/api/v1/admin/reports")
        .header("Accept", "application/json")
        .await
        .assert_unauthorized();
    app.get("/api/v1/tourist/reviews")
        .header("Accept", "application/json")
        .await
        .assert_unauthorized();
    app.get("/api/v1/guide/operational-issues")
        .header("Accept", "application/json")
        .await
        .assert_unauthorized();
    app.get("/api/v1/admin/destination-restrictions")
        .header("Accept", "application/json")
        .await
        .assert_unauthorized();
    app.get("/api/v1/notifications")
        .header("Accept", "application/json")
        .await
        .assert_unauthorized();
}
