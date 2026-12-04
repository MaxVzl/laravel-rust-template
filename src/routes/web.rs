use laravel::auth::{Authenticate, RedirectIfAuthenticated, RequireVerifiedEmail};
use laravel::http::middleware::PreventRequestForgery;
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::auth::{
    email_verification, passkey_confirmation, passkey_login, password_confirmation, password_reset, registration,
    session, two_factor_challenge,
};
use crate::http::handlers::settings::{passkeys, password, profile, security, two_factor};
use crate::http::handlers::{dashboard, welcome};
use crate::http::middleware::require_password;

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", session::create);
        route.post("/login", session::store);
        route.get("/two-factor-challenge", two_factor_challenge::create);
        route.post("/two-factor-challenge", two_factor_challenge::store);
        route.get("/register", registration::create);
        route.post("/register", registration::store);
        route.get("/forgot-password", password_reset::create);
        route
            .post("/forgot-password", password_reset::store)
            .middleware(Throttle::per_minute(6).bucket("password-reset"));
        route.get("/reset-password/{token}", password_reset::edit);
        route.post("/reset-password", password_reset::update);
        route
            .get("/passkeys/login/options", passkey_login::options)
            .middleware(Throttle::per_minute(10).bucket("passkeys"));
        route
            .post("/passkeys/login", passkey_login::store)
            .middleware(Throttle::per_minute(10).bucket("passkeys"));
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", session::destroy);
        route.redirect("/settings", "/settings/profile");
        route.get("/settings/profile", profile::edit);
        route.patch("/settings/profile", profile::update);
        route.get("/user/confirm-password", password_confirmation::show);
        route.post("/user/confirm-password", password_confirmation::store);
        route
            .get("/user/confirm-password/passkey/options", passkey_confirmation::options)
            .middleware(Throttle::per_minute(10).bucket("passkeys"));
        route
            .post("/user/confirm-password/passkey", passkey_confirmation::store)
            .middleware(Throttle::per_minute(10).bucket("passkeys"));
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
            route
                .post("/user/two-factor-authentication", two_factor::authentication::store)
                .middleware(require_password::require_password);
            route
                .delete("/user/two-factor-authentication", two_factor::authentication::destroy)
                .middleware(require_password::require_password);
            route
                .post(
                    "/user/confirmed-two-factor-authentication",
                    two_factor::confirmation::store,
                )
                .middleware(require_password::require_password);
            route
                .get("/user/two-factor-qr-code", two_factor::qr_code::show)
                .middleware(require_password::require_password);
            route
                .get("/user/two-factor-secret-key", two_factor::secret_key::show)
                .middleware(require_password::require_password);
            route
                .get("/user/two-factor-recovery-codes", two_factor::recovery_codes::index)
                .middleware(require_password::require_password);
            route
                .post("/user/two-factor-recovery-codes", two_factor::recovery_codes::store)
                .middleware(require_password::require_password);
            route
                .get("/user/passkeys/options", passkeys::options::show)
                .middleware(require_password::require_password)
                .middleware(Throttle::per_minute(10).bucket("passkeys"));
            route
                .post("/user/passkeys", passkeys::store)
                .middleware(require_password::require_password)
                .middleware(Throttle::per_minute(10).bucket("passkeys"));
            route
                .delete("/user/passkeys/{passkey}", passkeys::destroy)
                .middleware(require_password::require_password);
            route.inertia("/settings/appearance", "settings/appearance");
        });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
