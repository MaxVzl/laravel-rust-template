use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{ValidRequest, invalid};

use crate::http::handlers::auth::two_factor_challenge;
use crate::http::handlers::dashboard;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required)]
    password: Password,
    #[serde(default)]
    remember: bool,
}

#[laravel::auth::page(login)]
pub async fn create() -> Page {
    inertia::render("auth/login", props! { canResetPassword => true })
}

pub async fn store(auth: Auth<User>, session: Session, login: ValidRequest<Login>) -> laravel::Result<Redirect> {
    let limit = Limit::per_minute(5);
    let key = format!("login:{}|{}", login.email, login.request().ip());

    if let Err(throttled) = rate_limit::check(&key, limit).await? {
        let seconds = throttled.retry_after().as_secs().max(1);

        invalid!(email => format!("Too many login attempts. Please try again in {seconds} seconds."));
    }

    let Some(user) = auth.validate(&login.email, &login.password).await? else {
        rate_limit::hit(&key, limit).await?;

        invalid!(email => "These credentials do not match our records.");
    };

    rate_limit::clear(&key).await?;

    if user.has_two_factor_enabled() {
        session.regenerate()?;
        session.put("login.id", user.id);
        session.put("login.remember", login.remember);

        return Ok(Redirect::route(two_factor_challenge::create, ()));
    }

    auth.login(&user).remember(login.remember).await?;

    Ok(Redirect::intended(dashboard::show, ()))
}

pub async fn destroy(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;

    inertia.clear_history();

    Ok(Redirect::to("/"))
}
