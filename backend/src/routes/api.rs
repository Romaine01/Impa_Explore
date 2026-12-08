use crate::http::handlers::{bookings, destinations, public_catalog};
use laravel::prelude::*;
use serde_json::json;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));
    route.get("/v1/destinations", destinations::index);
    route.get("/v1/experiences", public_catalog::experiences);
    route.get("/v1/guides", public_catalog::guides);
    route.get("/v1/reviews", public_catalog::reviews);
    route.get("/v1/itineraries", public_catalog::itineraries);
    route.get("/v1/booking-options/{slug}", bookings::options);
    route.get("/v1/marketplace/{kind}", public_catalog::browse);
    route.get("/v1/destinations/{slug}", public_catalog::destination);
    route.get("/v1/experiences/{slug}", public_catalog::experience);
    route.get("/v1/guides/{slug}", public_catalog::guide);

    route.fallback(async || laravel::abort(404));
}
