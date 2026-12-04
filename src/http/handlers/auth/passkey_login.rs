use laravel::auth::Auth;
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::{Value, json};
use webauthn_rs::prelude::{AuthenticationResult, DiscoverableAuthentication, PublicKeyCredential};

use super::{UNVERIFIED_PASSKEY, intended_url};
use crate::models::{Credential, Passkey, User};
use crate::webauthn::{user_handle, webauthn};

const AUTHENTICATION: &str = "passkeys.authentication";

#[laravel::input]
#[validate(anyone)]
pub struct PasskeyLogin {
    #[validate(required)]
    credential: Value,
}

pub async fn options(session: Session) -> laravel::Result<Json<Value>> {
    let (challenge, state) = webauthn()?.start_discoverable_authentication()?;

    session.put(AUTHENTICATION, state);

    Ok(Json(json!({ "options": challenge.public_key })))
}

pub async fn store(
    auth: Auth<User>,
    session: Session,
    Valid(input): Valid<PasskeyLogin>,
) -> laravel::Result<Json<Value>> {
    let Some(state) = session.pull::<DiscoverableAuthentication>(AUTHENTICATION) else {
        invalid!(credential => UNVERIFIED_PASSKEY);
    };

    let Some((user, passkey, result)) = verify(input.credential, state).await? else {
        invalid!(credential => UNVERIFIED_PASSKEY);
    };

    passkey.record_use(&result).await?;
    auth.login(&user).await?;

    Ok(Json(json!({ "redirect": intended_url(&session)? })))
}

/// The user and passkey behind a valid assertion. Every failure is `None`, so the response
/// never reveals whether a credential or an account exists.
async fn verify(
    credential: Value,
    state: DiscoverableAuthentication,
) -> laravel::Result<Option<(User, Passkey, AuthenticationResult)>> {
    let webauthn = webauthn()?;
    let response = match serde_json::from_value::<PublicKeyCredential>(credential) {
        Ok(response) => response,
        Err(error) => {
            tracing::debug!(%error, "passkey verification failed");
            return Ok(None);
        }
    };
    let (handle, credential_id) = match webauthn.identify_discoverable_authentication(&response) {
        Ok(identified) => identified,
        Err(error) => {
            tracing::debug!(%error, "passkey verification failed");
            return Ok(None);
        }
    };

    let passkey = Passkey::first_where(Passkey::credential_id.eq(Credential::encode_id(credential_id))).await?;
    // webauthn-rs leaves it to us to check that the user handle belongs to the credential's owner.
    let Some(passkey) = passkey.filter(|passkey| user_handle(passkey.user_id) == handle) else {
        return Ok(None);
    };

    let result = match webauthn.finish_discoverable_authentication_v2(&response, state, &passkey.credential.0) {
        Ok(result) => result,
        Err(error) => {
            tracing::debug!(%error, "passkey verification failed");
            return Ok(None);
        }
    };

    Ok(User::find(passkey.user_id).await?.map(|user| (user, passkey, result)))
}
