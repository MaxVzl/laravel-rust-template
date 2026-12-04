use laravel::auth::{Authenticate, RedirectIfAuthenticated, RequireVerifiedEmail};
use laravel::http::middleware::PreventRequestForgery;
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::auth::{email_verification, password_confirmation, password_reset, registration, session};
use crate::http::handlers::settings::{password, profile, security};
use crate::http::handlers::{dashboard, welcome};
use crate::http::middleware::require_password;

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
        route.redirect("/settings", "/settings/profile");
        route.get("/settings/profile", profile::edit);
        route.patch("/settings/profile", profile::update);
        route.get("/user/confirm-password", password_confirmation::show);
        route.post("/user/confirm-password", password_confirmation::store);
        route.get("/verify-email", email_verification::show);
        route
            .post("/email/verification-notification", email_verification::store)
            .middleware(Throttle::per_minute(6).bucket("verification-resend"));
        route
            .get("/verify-email/{id}/{hash}", email_verification::verify)
            .middleware(Throttle::per_minute(6).bucket("verification-verify"));
    });

    route
        .middleware(Authenticate)
        .middleware(RequireVerifiedEmail)
        .group(|route| {
            route.get("/dashboard", dashboard::show);
            route.delete("/settings/profile", profile::destroy);
            route
                .get("/settings/security", security::edit)
                .middleware(require_password::require_password);
            route
                .put("/settings/password", password::update)
                .middleware(Throttle::per_minute(6).bucket("password-update"));
            route.inertia("/settings/appearance", "settings/appearance");
        });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
