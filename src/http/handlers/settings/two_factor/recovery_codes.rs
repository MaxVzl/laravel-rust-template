use laravel::auth::Authenticated;
use laravel::model::update;
use laravel::prelude::*;

use crate::models::User;
use crate::models::two_factor;

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Vec<String>>> {
    user.two_factor_secret.as_ref().or_abort(404)?;
    let codes = user.two_factor_recovery_codes.as_deref().cloned().unwrap_or_default();

    Ok(Json(codes))
}

pub async fn store(Authenticated(mut user): Authenticated<User>) -> laravel::Result<Redirect> {
    update!(user {
        two_factor_recovery_codes: two_factor::generate_recovery_codes()
    })
    .await?;

    Ok(Redirect::back())
}
