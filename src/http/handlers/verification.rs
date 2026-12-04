use laravel::auth::EmailVerification;
use laravel::prelude::*;

use crate::models::User;

#[laravel::auth::page(verify_email)]
pub async fn verify(verification: EmailVerification<User>) -> laravel::Result<Redirect> {
    verification.verify().await?;

    Ok(Redirect::to("/").with("status", "Your email is verified."))
}
