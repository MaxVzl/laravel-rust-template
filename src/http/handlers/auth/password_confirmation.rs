use laravel::auth::Authenticated;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::http::handlers::dashboard;
use crate::http::middleware::require_password;
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct ConfirmPassword {
    #[validate(required, current_password)]
    password: Password,
}

pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let has_passkeys = user.passkeys().exists().await?;

    Ok(inertia::render(
        "auth/confirm-password",
        props! { hasPasskeys => has_passkeys },
    ))
}

pub async fn store(session: Session, _form: Valid<ConfirmPassword>) -> Redirect {
    require_password::confirm(&session);

    Redirect::intended(dashboard::show, ())
}
