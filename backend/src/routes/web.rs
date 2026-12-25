use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{
    accounts, admin_dashboard, booking_operations, bookings, guide_applications, guide_destinations, guide_favorites,
    guide_gallery, itinerary_management, marketplace_management, notifications, profile_photos, reports, reviews,
    safety, tourist_experiences, welcome, workspaces,
};
use laravel::http::middleware::Throttle;

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("/api/v1/auth/csrf", accounts::csrf);
    route.get("/api/v1/auth/login-page", accounts::login_page);
    route
        .post("/api/v1/auth/register", accounts::register)
        .middleware(Throttle::per_minute(5).bucket("register"));
    route
        .post("/api/v1/auth/login", accounts::login)
        .middleware(Throttle::per_minute(10).bucket("login"));
    route
        .post("/api/v1/auth/admin-login", accounts::admin_login)
        .middleware(Throttle::per_minute(5).bucket("admin-login"));
    route.get("/api/v1/auth/admin-mfa/status", accounts::admin_mfa_status);
    route.post("/api/v1/auth/admin-mfa/setup", accounts::admin_mfa_setup);
    route.post("/api/v1/auth/admin-mfa/cancel", accounts::admin_mfa_cancel);
    route
        .post("/api/v1/auth/admin-mfa/confirm", accounts::admin_mfa_confirm)
        .middleware(Throttle::per_minute(10).bucket("admin-mfa"));
    route
        .post("/api/v1/auth/admin-mfa/verify", accounts::admin_mfa_verify)
        .middleware(Throttle::per_minute(10).bucket("admin-mfa"));
    route
        .post("/api/v1/admin/mfa/recovery-regenerate", accounts::admin_mfa_regenerate)
        .middleware(Throttle::per_minute(2).bucket("admin-mfa-recovery"));
    route.get("/api/v1/auth/me", accounts::me);
    route.post("/api/v1/auth/logout", accounts::logout);
    route.put("/api/v1/auth/profile", accounts::update_profile);
    route.put("/api/v1/auth/password", accounts::update_password);
    route.get("/api/v1/profile-photo", profile_photos::show);
    route
        .post("/api/v1/profile-photo", profile_photos::upload)
        .middleware(Throttle::per_minute(10).bucket("profile-photo-upload"));
    route
        .delete("/api/v1/profile-photo", profile_photos::destroy)
        .middleware(Throttle::per_minute(5).bucket("profile-photo-delete"));
    route.get("/api/v1/auth/verify-email", accounts::verification_notice);
    route
        .post("/api/v1/auth/verify-email", accounts::resend_verification)
        .middleware(Throttle::per_minute(3).bucket("verify-resend"));
    route
        .get("/api/v1/auth/verify-email/{id}/{hash}", accounts::verify_email)
        .middleware(Throttle::per_minute(6).bucket("verify-link"));
    route
        .post("/api/v1/auth/forgot-password", accounts::forgot_password)
        .middleware(Throttle::per_minute(5).bucket("forgot-password"));
    route.get("/reset-password/{token}", accounts::reset_link);
    route
        .post("/api/v1/auth/reset-password", accounts::reset_password)
        .middleware(Throttle::per_minute(5).bucket("reset-password"));
    route.get("/api/v1/workspaces/tourist", workspaces::tourist);
    route.get("/api/v1/workspaces/guide", workspaces::guide);
    route.get("/api/v1/workspaces/admin", workspaces::admin);
    route.get("/api/v1/tourist/bookings", bookings::tourist_index);
    route.get("/api/v1/tourist/guide-favorites", guide_favorites::index);
    route
        .post("/api/v1/tourist/guide-favorites/{slug}", guide_favorites::store)
        .middleware(Throttle::per_minute(20).bucket("guide-favorites"));
    route
        .delete("/api/v1/tourist/guide-favorites/{slug}", guide_favorites::destroy)
        .middleware(Throttle::per_minute(20).bucket("guide-favorites"));
    route
        .post("/api/v1/tourist/bookings", bookings::create)
        .middleware(Throttle::per_minute(5).bucket("booking-create"));
    route.post("/api/v1/tourist/bookings/{id}/cancel", bookings::tourist_cancel);
    route
        .post(
            "/api/v1/tourist/bookings/{id}/cancel-detailed",
            booking_operations::tourist_cancel_detailed,
        )
        .middleware(Throttle::per_minute(10).bucket("booking-ops"));
    route
        .post(
            "/api/v1/tourist/bookings/{id}/payments",
            booking_operations::tourist_report_payment,
        )
        .middleware(Throttle::per_minute(6).bucket("payment-report"));
    route.post(
        "/api/v1/tourist/bookings/{id}/refund-response",
        booking_operations::tourist_respond_refund,
    );
    route.post(
        "/api/v1/tourist/bookings/{id}/reschedule-response",
        booking_operations::tourist_respond_reschedule,
    );
    route
        .post(
            "/api/v1/tourist/bookings/{id}/transfer",
            booking_operations::tourist_request_transfer,
        )
        .middleware(Throttle::per_minute(6).bucket("booking-transfer"));
    route.post(
        "/api/v1/tourist/bookings/{id}/no-show-dispute",
        booking_operations::tourist_dispute_no_show,
    );
    route.get("/api/v1/tourist/reports", reports::tourist_index);
    route
        .post("/api/v1/tourist/reports", reports::tourist_store)
        .middleware(Throttle::per_minute(5).bucket("booking-reports"));
    route
        .post("/api/v1/reports/content", reports::content_store)
        .middleware(Throttle::per_minute(5).bucket("content-reports"));
    route.get("/api/v1/tourist/reviews", reviews::tourist_index);
    route.get("/api/v1/tourist/experiences", tourist_experiences::index);
    route
        .post("/api/v1/tourist/experiences", tourist_experiences::store)
        .middleware(Throttle::per_minute(10).bucket("tourist-exp-store"));
    route.get("/api/v1/tourist/experiences/{id}", tourist_experiences::show);
    route
        .put("/api/v1/tourist/experiences/{id}", tourist_experiences::update)
        .middleware(Throttle::per_minute(10).bucket("tourist-exp-update"));
    route.delete("/api/v1/tourist/experiences/{id}", tourist_experiences::destroy);
    route
        .post(
            "/api/v1/tourist/experiences/{id}/photos",
            tourist_experiences::upload_photo,
        )
        .middleware(Throttle::per_minute(15).bucket("tourist-exp-photos"));
    route
        .put(
            "/api/v1/tourist/experiences/{id}/photos/{photo_id}",
            tourist_experiences::replace_photo,
        )
        .middleware(Throttle::per_minute(15).bucket("tourist-exp-photos"));
    route.delete(
        "/api/v1/tourist/experiences/{id}/photos/{photo_id}",
        tourist_experiences::destroy_photo,
    );
    route
        .post("/api/v1/tourist/reviews", reviews::store)
        .middleware(Throttle::per_minute(6).bucket("reviews-store"));
    route
        .put("/api/v1/tourist/reviews/{id}", reviews::update)
        .middleware(Throttle::per_minute(6).bucket("reviews-update"));
    route
        .post("/api/v1/reviews/{id}/report", reviews::report)
        .middleware(Throttle::per_minute(5).bucket("reviews-report"));
    route.get("/api/v1/guide/bookings", bookings::guide_index);
    route.get("/api/v1/guide/booking-policy", booking_operations::guide_policy);
    route.put("/api/v1/guide/booking-policy", booking_operations::save_guide_policy);
    route.get("/api/v1/guide/transportation", booking_operations::guide_transportation);
    route.put(
        "/api/v1/guide/transportation",
        booking_operations::save_guide_transportation,
    );
    route.post(
        "/api/v1/guide/bookings/{id}/transportation",
        booking_operations::confirm_transportation,
    );
    route
        .post(
            "/api/v1/guide/bookings/{id}/payments",
            booking_operations::guide_record_payment,
        )
        .middleware(Throttle::per_minute(15).bucket("guide-payments"));
    route.post(
        "/api/v1/guide/bookings/{id}/cancel-detailed",
        booking_operations::guide_cancel_detailed,
    );
    route.post(
        "/api/v1/guide/bookings/{id}/refund",
        booking_operations::guide_update_refund,
    );
    route.post(
        "/api/v1/guide/bookings/{id}/reschedule",
        booking_operations::guide_propose_reschedule,
    );
    route.post(
        "/api/v1/guide/bookings/{id}/transfer-decision",
        booking_operations::guide_decide_transfer,
    );
    route.post(
        "/api/v1/guide/bookings/{id}/no-show",
        booking_operations::guide_report_no_show,
    );
    route.post("/api/v1/guide/bookings/{id}/{action}", bookings::guide_decide);
    route.get("/api/v1/guide/offers", bookings::guide_offers);
    route.post("/api/v1/guide/offers", bookings::save_offer);
    route.get("/api/v1/guide/departures", bookings::departures);
    route.post("/api/v1/guide/departures", bookings::create_departure);
    route.post("/api/v1/guide/departures/{id}/{action}", bookings::change_departure);
    route.get("/api/v1/guide/calendar/{month}", bookings::calendar);
    route.post("/api/v1/guide/calendar/{date}/{action}", bookings::block_date);
    route.get("/api/v1/guide/operational-issues", safety::guide_issues);
    route
        .post("/api/v1/guide/operational-issues", safety::guide_store_issue)
        .middleware(Throttle::per_minute(10).bucket("guide-ops"));
    route.get("/api/v1/notifications", notifications::index);
    route.post("/api/v1/notifications/read-all", notifications::read_all);
    route.post("/api/v1/notifications/{id}/read", notifications::read);
    route.post("/api/v1/notifications/{id}/unread", notifications::unread);
    route.get("/api/v1/admin/marketplace/{kind}", marketplace_management::index);
    route.get("/api/v1/admin/dashboard-summary", admin_dashboard::summary);
    route.post("/api/v1/admin/marketplace/{kind}", marketplace_management::store);
    route.put(
        "/api/v1/admin/marketplace/{kind}/{slug}",
        marketplace_management::update,
    );
    route.post(
        "/api/v1/admin/marketplace/{kind}/{slug}/publication",
        marketplace_management::publish,
    );
    route.post(
        "/api/v1/admin/marketplace/{kind}/{slug}/archive",
        marketplace_management::archive,
    );
    route.post(
        "/api/v1/admin/destinations/{slug}/availability",
        marketplace_management::availability,
    );
    route.post(
        "/api/v1/admin/marketplace/{kind}/{slug}/cover",
        marketplace_management::cover,
    );
    route
        .delete(
            "/api/v1/admin/marketplace/{kind}/{slug}/cover",
            marketplace_management::remove_cover,
        )
        .middleware(Throttle::per_minute(5).bucket("admin-cover-delete"));
    route.get("/api/v1/guide/profile", marketplace_management::my_profile);
    route.put("/api/v1/guide/profile", marketplace_management::save_profile);
    route.get("/api/v1/guide/destinations", guide_destinations::index);
    route
        .post("/api/v1/guide/destinations", guide_destinations::store)
        .middleware(Throttle::per_minute(10).bucket("guide-dest-store"));
    route
        .put("/api/v1/guide/destinations/{slug}", guide_destinations::update)
        .middleware(Throttle::per_minute(10).bucket("guide-dest-update"));
    route.delete("/api/v1/guide/destinations/{slug}", guide_destinations::destroy);
    route
        .post(
            "/api/v1/guide/destinations/{slug}/photos",
            guide_destinations::upload_photo,
        )
        .middleware(Throttle::per_minute(15).bucket("guide-dest-photos"));
    route
        .delete(
            "/api/v1/guide/destinations/{slug}/photos",
            guide_destinations::remove_photo,
        )
        .middleware(Throttle::per_minute(5).bucket("guide-dest-photo-delete"));
    route.get("/api/v1/guide/itineraries", itinerary_management::index);
    route.post("/api/v1/guide/itineraries", itinerary_management::store);
    route.put("/api/v1/guide/itineraries/{slug}", itinerary_management::update);
    route.get("/api/v1/guide/gallery", guide_gallery::index);
    route
        .post("/api/v1/guide/gallery", guide_gallery::store)
        .middleware(Throttle::per_minute(15).bucket("guide-gallery"));
    route
        .put("/api/v1/guide/gallery/{id}", guide_gallery::replace)
        .middleware(Throttle::per_minute(15).bucket("guide-gallery"));
    route
        .delete("/api/v1/guide/gallery/{id}", guide_gallery::destroy)
        .middleware(Throttle::per_minute(5).bucket("guide-gallery-delete"));
    route.post(
        "/api/v1/guide/gallery/{id}/profile-picture",
        guide_gallery::profile_picture,
    );
    route.get("/api/v1/admin/guide-profiles", marketplace_management::guide_profiles);
    route.post(
        "/api/v1/admin/guide-profiles/{slug}/publication",
        marketplace_management::approve_guide,
    );
    route.post("/api/v1/guide-applications", guide_applications::store);
    route.get("/api/v1/guide-applications/mine", guide_applications::mine);
    route.get("/api/v1/admin/guide-applications", guide_applications::index);
    route.post(
        "/api/v1/admin/guide-applications/{id}/decision",
        guide_applications::decide,
    );
    route.get("/api/v1/admin/reports", reports::admin_index);
    route.post("/api/v1/admin/reports/{id}/moderate", reports::admin_moderate);
    route.get("/api/v1/admin/destination-restrictions", safety::admin_restrictions);
    route.post(
        "/api/v1/admin/destination-restrictions",
        safety::admin_store_restriction,
    );
    route.post(
        "/api/v1/admin/destination-restrictions/{id}/toggle",
        safety::admin_toggle_restriction,
    );

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
