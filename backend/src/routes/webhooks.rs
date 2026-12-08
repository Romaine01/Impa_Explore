use laravel::prelude::*;

use crate::http::handlers::resend_webhooks;

pub fn routes(route: &mut Router) {
    route.post("/webhooks/resend", resend_webhooks::receive);
}
