use laravel::auth::Authenticated;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::models::User;
use crate::models::two_factor;

pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Value>> {
    let secret = user.two_factor_secret.as_deref().or_abort(404)?;
    let url = two_factor::otpauth_url(secret, &user.email)?;

    Ok(Json(json!({ "svg": two_factor::qr_code_svg(&url), "url": url })))
}
