pub mod email_verification;
pub mod passkey_confirmation;
pub mod passkey_login;
pub mod password_confirmation;
pub mod password_reset;
pub mod registration;
pub mod session;
pub mod two_factor_challenge;

use laravel::prelude::*;

use crate::http::handlers::dashboard;

/// Client-side hint shared by every form that sets a new password.
pub const PASSWORD_RULES: &str = "minlength: 8;";

pub(crate) const UNVERIFIED_PASSKEY: &str = "The passkey could not be verified.";

/// Where `Redirect::intended` would send the user, for clients that navigate on their own.
fn intended_url(session: &Session) -> laravel::Result<String> {
    match session.pull::<String>("url.intended") {
        Some(url) => Ok(url),
        None => laravel::url::route(dashboard::show, ()),
    }
}
