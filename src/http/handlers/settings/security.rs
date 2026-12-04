use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::Dates;
use serde_json::json;

use crate::http::handlers::auth::PASSWORD_RULES;
use crate::models::{Passkey, User};

pub async fn edit(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let passkeys = user
        .passkeys()
        .order_by(Passkey::id.desc())
        .get()
        .await?
        .iter()
        .map(|passkey| {
            json!({
                "id": passkey.id,
                "name": passkey.name,
                "authenticator": null,
                "created_at_diff": passkey.created_at.for_humans(),
                "last_used_at_diff": passkey.last_used_at.map(|at| at.for_humans()),
            })
        })
        .collect::<Vec<_>>();

    Ok(inertia::render(
        "settings/security",
        props! {
            passwordRules => PASSWORD_RULES,
            canManageTwoFactor => true,
            twoFactorEnabled => user.has_two_factor_enabled(),
            requiresConfirmation => true,
            canManagePasskeys => true,
            passkeys => passkeys
        },
    ))
}
