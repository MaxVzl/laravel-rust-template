use laravel::auth::Authenticated;
use laravel::model::update;
use laravel::prelude::*;

use crate::models::User;
use crate::models::two_factor;

pub async fn store(Authenticated(mut user): Authenticated<User>) -> laravel::Result<Redirect> {
    if !user.has_two_factor_enabled() {
        update!(user {
            two_factor_secret: two_factor::generate_secret(),
            two_factor_recovery_codes: two_factor::generate_recovery_codes(),
            two_factor_confirmed_at: None
        })
        .await?;
    }

    Ok(Redirect::back())
}

pub async fn destroy(Authenticated(mut user): Authenticated<User>) -> laravel::Result<Redirect> {
    update!(user {
        two_factor_secret: None,
        two_factor_recovery_codes: None,
        two_factor_confirmed_at: None
    })
    .await?;

    Ok(Redirect::back())
}
