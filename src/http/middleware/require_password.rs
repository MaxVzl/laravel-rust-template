use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::http::handlers::auth::password_confirmation;

/// Seconds a password confirmation stays valid.
const CONFIRMATION_TTL: i64 = 10_800;

const CONFIRMED_AT: &str = "auth.password_confirmed_at";

fn now() -> i64 {
    laravel::now().timestamp().as_second()
}

pub fn confirm(session: &Session) {
    session.put(CONFIRMED_AT, now());
}

#[middleware]
pub async fn require_password(session: Session, request: Request, next: Next) -> laravel::Result<Response> {
    let confirmed_at: Option<i64> = session.get(CONFIRMED_AT);

    if confirmed_at.is_some_and(|at| now().saturating_sub(at) < CONFIRMATION_TTL) {
        return Ok(next.run(request).await);
    }

    if request.wants_json() {
        return Ok(laravel::abort(423).into_response());
    }

    // `Redirect::intended` reads this key, but only `Authenticate` writes it publicly.
    if request.method().as_str() == "GET" {
        session.put("url.intended", request.full_url());
    }

    Ok(redirect!(password_confirmation::show).into_response())
}
