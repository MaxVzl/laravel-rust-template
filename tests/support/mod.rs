use serde_json::{Value, json};
use webauthn_authenticator_rs::WebauthnAuthenticator;
use webauthn_authenticator_rs::softpasskey::SoftPasskey;
use webauthn_rs::prelude::{CreationChallengeResponse, RequestChallengeResponse, Url};

/// A software authenticator that answers WebAuthn ceremonies the way a browser would.
pub struct Authenticator {
    token: SoftPasskey,
    /// The id of the last registered credential and the user handle it was registered for.
    registered: Option<(Value, Value)>,
}

impl Authenticator {
    /// It claims user verification, as a platform authenticator does after a biometric check.
    pub fn new() -> Self {
        Self {
            token: SoftPasskey::new(true),
            registered: None,
        }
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
            .token
            .do_registration(origin(), challenge)
            .expect("the soft passkey registers");
        let credential = browser_json(serde_json::to_value(credential).expect("a serializable credential"));
        self.registered = Some((credential["id"].clone(), options["user"]["id"].clone()));

        credential
    }

    /// The `credential` a browser sends for the `options` of a login or confirmation, signed with
    /// the last registered credential.
    #[allow(dead_code, reason = "each test crate compiles its own copy of the support module")]
    pub fn authenticate(&mut self, options: &Value) -> Value {
        let (id, user_handle) = self.registered.clone().expect("a registered credential");

        // The soft token only signs for a listed credential, and a discoverable ceremony lists none.
        let mut options = options.clone();
        options["allowCredentials"] = json!([{ "type": "public-key", "id": id }]);
        let challenge: RequestChallengeResponse =
            serde_json::from_value(json!({ "publicKey": options })).expect("authentication options");

        let credential = self
            .token
            .do_authentication(origin(), challenge)
            .expect("the soft passkey signs");
        let mut credential = browser_json(serde_json::to_value(credential).expect("a serializable credential"));

        // A discoverable credential returns the user handle it was registered with; the soft token doesn't.
        credential["response"]["userHandle"] = user_handle;

        credential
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
