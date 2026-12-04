use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};

use crate::http::handlers::auth::PASSWORD_RULES;
use crate::models::User;

pub async fn edit(Authenticated(user): Authenticated<User>) -> Page {
    inertia::render(
        "settings/security",
        props! {
            passwordRules => PASSWORD_RULES,
            canManageTwoFactor => true,
            twoFactorEnabled => user.has_two_factor_enabled(),
            requiresConfirmation => true
        },
    )
}
