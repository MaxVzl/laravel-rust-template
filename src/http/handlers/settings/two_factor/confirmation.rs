use laravel::auth::Authenticated;
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::User;
use crate::models::two_factor;

#[laravel::input]
#[validate(authenticated, form = "confirmTwoFactorAuthentication")]
pub struct ConfirmTwoFactor {
    #[validate(required)]
    code: String,
}

pub async fn store(
    Authenticated(mut user): Authenticated<User>,
    Valid(form): Valid<ConfirmTwoFactor>,
) -> laravel::Result<Redirect> {
    let valid = match user.two_factor_secret.as_deref() {
        Some(secret) => two_factor::verify_code(user.id, secret, &form.code).await?,
        None => false,
    };

    if !valid {
        invalid!(code => "The provided two factor authentication code was invalid.");
    }

    update!(user {
        two_factor_confirmed_at: laravel::now()
    })
    .await?;

    Ok(Redirect::back())
}
