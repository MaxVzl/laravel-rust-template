use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::PreventRequestForgery;
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::auth::{registration, session};
use crate::http::handlers::{dashboard, verification, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", session::create);
        route.post("/login", session::store);
        route.get("/register", registration::create);
        route.post("/register", registration::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", session::destroy);
        route.get("/dashboard", dashboard::show);
    });

    route
        .get("/verify-email/{id}/{hash}", verification::verify)
        .middleware(Authenticate)
        .middleware(Throttle::per_minute(6).bucket("verification-verify"));

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
