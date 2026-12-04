pub mod options;

use laravel::auth::Authenticated;
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::{Value, json};
use webauthn_rs::prelude::{PasskeyRegistration, RegisterPublicKeyCredential};

use crate::models::{Credential, Passkey, User};
use crate::webauthn::webauthn;

const REGISTRATION: &str = "passkeys.registration";

const UNVERIFIED: &str = "The passkey could not be verified.";

#[laravel::input]
#[validate(authenticated)]
pub struct StorePasskey {
    #[validate(required, max_length(255))]
    name: String,
    #[validate(required)]
    credential: Value,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Valid(input): Valid<StorePasskey>,
) -> laravel::Result<Json<Value>> {
    let Some(state) = session.pull::<PasskeyRegistration>(REGISTRATION) else {
        invalid!(credential => UNVERIFIED);
    };

    let webauthn = webauthn()?;
    let registered = serde_json::from_value::<RegisterPublicKeyCredential>(input.credential)
        .ok()
        .and_then(|response| webauthn.finish_passkey_registration(&response, &state).ok());
    let Some(registered) = registered else {
        invalid!(credential => UNVERIFIED);
    };

    let credential = Credential(registered);
    if Passkey::query()
        .filter(Passkey::credential_id.eq(credential.id()))
        .exists()
        .await?
    {
        invalid!(credential => UNVERIFIED);
    }

    create!(user.passkeys() {
        name: input.name,
        credential_id: credential.id(),
        credential: credential
    })
    .await?;

    Ok(Json(json!({})))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, passkey: Passkey) -> laravel::Result<Redirect> {
    laravel::abort_if(passkey.user_id != user.id, 404)?;
    passkey.delete().await?;

    Ok(Redirect::back())
}
