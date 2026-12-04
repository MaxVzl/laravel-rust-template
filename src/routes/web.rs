use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::PreventRequestForgery;
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::auth::{password_reset, registration, session};
use crate::http::handlers::{dashboard, verification, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", session::create);
        route.post("/login", session::store);
        route.get("/register", registration::create);
        route.post("/register", registration::store);
        route.get("/forgot-password", password_reset::create);
        route
            .post("/forgot-password", password_reset::store)
            .middleware(Throttle::per_minute(6).bucket("password-reset"));
        route.get("/reset-password/{token}", password_reset::edit);
        route.post("/reset-password", password_reset::update);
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
