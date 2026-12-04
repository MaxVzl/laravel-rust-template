use laravel::auth::Authenticated;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::models::User;

pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Value>> {
    let secret = user.two_factor_secret.as_deref().or_abort(404)?;

    Ok(Json(json!({ "secretKey": secret })))
}
