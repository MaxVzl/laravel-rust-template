use laravel::auth::Authenticated;
use laravel::prelude::*;
use serde_json::{Value, json};
use webauthn_rs_proto::ResidentKeyRequirement;

use super::REGISTRATION;
use crate::models::User;
use crate::webauthn::{user_handle, webauthn};

pub async fn show(Authenticated(user): Authenticated<User>, session: Session) -> laravel::Result<Json<Value>> {
    let existing = user
        .passkeys()
        .get()
        .await?
        .iter()
        .map(|passkey| passkey.credential.0.cred_id().clone())
        .collect();

    let (mut challenge, state) =
        webauthn()?.start_passkey_registration(user_handle(user.id), &user.email, &user.name, Some(existing))?;

    // webauthn-rs only offers to discourage resident keys for passkeys, but signing in without an
    // email needs a discoverable credential. The flag is a client hint the server can't verify.
    if let Some(selection) = challenge.public_key.authenticator_selection.as_mut() {
        selection.resident_key = Some(ResidentKeyRequirement::Required);
        selection.require_resident_key = true;
    }

    session.put(REGISTRATION, state);

    Ok(Json(json!({ "options": challenge.public_key })))
}
