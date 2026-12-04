use laravel::auth::Authenticated;
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::{Value, json};
use webauthn_rs::prelude::{PasskeyAuthentication, PublicKeyCredential};

use super::{UNVERIFIED_PASSKEY, intended_url};
use crate::http::middleware::require_password;
use crate::models::{Credential, Passkey, User};
use crate::webauthn::webauthn;

const CONFIRMATION: &str = "passkeys.confirmation";

#[laravel::input]
#[validate(authenticated)]
pub struct PasskeyConfirmation {
    #[validate(required)]
    credential: Value,
}

pub async fn options(Authenticated(user): Authenticated<User>, session: Session) -> laravel::Result<Json<Value>> {
    let credentials: Vec<_> = user
        .passkeys()
        .get()
        .await?
        .iter()
        .map(|passkey| passkey.credential.0.clone())
        .collect();

    let Ok((challenge, state)) = webauthn()?.start_passkey_authentication(&credentials) else {
        invalid!(credential => UNVERIFIED_PASSKEY);
    };

    session.put(CONFIRMATION, state);

    Ok(Json(json!({ "options": challenge.public_key })))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Valid(input): Valid<PasskeyConfirmation>,
) -> laravel::Result<Json<Value>> {
    let Some(state) = session.pull::<PasskeyAuthentication>(CONFIRMATION) else {
        invalid!(credential => UNVERIFIED_PASSKEY);
    };

    let response = match serde_json::from_value::<PublicKeyCredential>(input.credential) {
        Ok(response) => response,
        Err(error) => {
            tracing::debug!(%error, "passkey verification failed");
            invalid!(credential => UNVERIFIED_PASSKEY);
        }
    };

    // The state only allows the user's credentials; scoping the lookup refuses anyone else's too.
    let passkey = Passkey::query()
        .filter(Passkey::user_id.eq(user.id))
        .filter(Passkey::credential_id.eq(Credential::encode_id(response.get_credential_id())))
        .first()
        .await?;
    let Some(passkey) = passkey else {
        invalid!(credential => UNVERIFIED_PASSKEY);
    };

    let result = match webauthn()?.finish_passkey_authentication(&response, &state) {
        Ok(result) => result,
        Err(error) => {
            tracing::debug!(%error, "passkey verification failed");
            invalid!(credential => UNVERIFIED_PASSKEY);
        }
    };

    passkey.record_use(&result).await?;
    require_password::confirm(&session);

    Ok(Json(json!({ "redirect": intended_url(&session)? })))
}
