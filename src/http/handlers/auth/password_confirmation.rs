use laravel::hash::Password;
use laravel::inertia::{self, Page};
use laravel::prelude::*;

use crate::http::handlers::dashboard;
use crate::http::middleware::require_password;

#[laravel::input]
#[validate(authenticated)]
pub struct ConfirmPassword {
    #[validate(required, current_password)]
    password: Password,
}

pub async fn show() -> Page {
    inertia::render("auth/confirm-password", ())
}

pub async fn store(session: Session, _form: Valid<ConfirmPassword>) -> Redirect {
    require_password::confirm(&session);

    Redirect::intended(dashboard::show, ())
}
