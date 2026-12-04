use serde_json::{Value, json};
use webauthn_authenticator_rs::WebauthnAuthenticator;
use webauthn_authenticator_rs::softpasskey::SoftPasskey;
use webauthn_rs::prelude::{CreationChallengeResponse, Url};

/// A software authenticator that answers WebAuthn ceremonies the way a browser would.
pub struct Authenticator(SoftPasskey);

impl Authenticator {
    /// It claims user verification, as a platform authenticator does after a biometric check.
    pub fn new() -> Self {
        Self(SoftPasskey::new(true))
    }

    /// The `credential` a browser sends for the `options` of `GET /user/passkeys/options`.
    pub fn register(&mut self, options: &Value) -> Value {
        let mut challenge: CreationChallengeResponse =
            serde_json::from_value(json!({ "publicKey": options })).expect("registration options");

        // The soft token refuses to be asked for a resident key, although the server can't check for one.
        if let Some(selection) = challenge.public_key.authenticator_selection.as_mut() {
            selection.require_resident_key = false;
        }

        let credential = self
            .0
            .do_registration(origin(), challenge)
            .expect("the soft passkey registers");

        browser_json(serde_json::to_value(credential).expect("a serializable credential"))
    }
}

/// Renames `extensions` to `clientExtensionResults`, as `@simplewebauthn/browser` names it.
fn browser_json(mut credential: Value) -> Value {
    let object = credential.as_object_mut().expect("a credential object");
    let extensions = object.remove("extensions").unwrap_or_else(|| json!({}));
    object.insert("clientExtensionResults".into(), extensions);
    object.insert("authenticatorAttachment".into(), json!("cross-platform"));

    credential
}

fn origin() -> Url {
    Url::parse(&laravel::config().app.url).expect("APP_URL is a valid origin")
}
