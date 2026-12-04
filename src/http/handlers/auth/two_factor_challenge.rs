use laravel::auth::Auth;
use laravel::inertia::{self, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{ValidRequest, invalid};
use subtle::ConstantTimeEq;

use crate::http::handlers::auth::session;
use crate::http::handlers::dashboard;
use crate::models::User;
use crate::models::two_factor;

#[laravel::input]
#[validate(anyone)]
pub struct TwoFactorChallenge {
    code: Option<String>,
    recovery_code: Option<String>,
}

pub async fn create(session: Session) -> laravel::Result<Response> {
    if pending_user(&session).await?.is_none() {
        return Ok(Redirect::route(session::create, ()).into_response());
    }

    Ok(inertia::render("auth/two-factor-challenge", props! {}).into_response())
}

pub async fn store(
    auth: Auth<User>,
    session: Session,
    challenge: ValidRequest<TwoFactorChallenge>,
) -> laravel::Result<Response> {
    let Some(mut user) = pending_user(&session).await? else {
        return Ok(Redirect::route(session::create, ()).into_response());
    };

    let recovery_code = challenge.recovery_code.as_deref().filter(|code| !code.is_empty());
    let code = challenge.code.as_deref().filter(|code| !code.is_empty());

    let limit = Limit::per_minute(5);
    let key = format!("two-factor:{}", user.id);

    if let Err(throttled) = rate_limit::attempt(&key, limit).await? {
        let seconds = throttled.retry_after().as_secs().max(1);
        let message = format!("Too many login attempts. Please try again in {seconds} seconds.");

        if recovery_code.is_some() {
            invalid!(recovery_code => message);
        }
        invalid!(code => message);
    }

    if let Some(recovery_code) = recovery_code {
        let mut codes = user.two_factor_recovery_codes.as_deref().cloned().unwrap_or_default();

        let Some(position) = matching_position(&codes, recovery_code) else {
            invalid!(recovery_code => "The provided two factor recovery code was invalid.");
        };

        codes[position] = two_factor::generate_recovery_code();
        update!(user {
            two_factor_recovery_codes: codes
        })
        .await?;
    } else {
        let secret = user.two_factor_secret.as_deref().cloned().unwrap_or_default();

        if !two_factor::verify_code(user.id, &secret, code.unwrap_or_default()).await? {
            invalid!(code => "The provided two factor authentication code was invalid.");
        }
    }

    rate_limit::clear(&key).await?;

    let remember = session.get::<bool>("login.remember").unwrap_or(false);
    auth.login(&user).remember(remember).await?;
    session.forget("login.id");
    session.forget("login.remember");

    Ok(Redirect::intended(dashboard::show, ()).into_response())
}

/// Compares every stored code so the time taken doesn't reveal which one matched.
fn matching_position(codes: &[String], submitted: &str) -> Option<usize> {
    let mut position = None;

    for (index, stored) in codes.iter().enumerate() {
        if bool::from(stored.as_bytes().ct_eq(submitted.as_bytes())) && position.is_none() {
            position = Some(index);
        }
    }

    position
}

async fn pending_user(session: &Session) -> laravel::Result<Option<User>> {
    let user = match session.get::<u64>("login.id") {
        Some(id) => User::find(id).await?.filter(User::has_two_factor_enabled),
        None => None,
    };

    if user.is_none() {
        session.forget("login.id");
        session.forget("login.remember");
    }

    Ok(user)
}
