use laravel::auth::Authenticate;
use laravel::http::middleware::PreventRequestForgery;
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::{verification, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route
        .get("/verify-email/{id}/{hash}", verification::verify)
        .middleware(Authenticate)
        .middleware(Throttle::per_minute(6).bucket("verification-verify"));

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
