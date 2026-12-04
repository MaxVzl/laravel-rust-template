use laravel::inertia::{self, Page, props};

use crate::http::handlers::auth::PASSWORD_RULES;

pub async fn edit() -> Page {
    inertia::render("settings/security", props! { passwordRules => PASSWORD_RULES })
}
