use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use laravel::crypt::Encrypted;
use laravel::db;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model, update};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::json;
use webauthn_rs::prelude::{AuthenticationResult, Passkey as WebauthnPasskey};

use super::User;

/// The WebAuthn credential of a passkey. A newtype, because `db::Json` can't be derived on a foreign type.
#[derive(Clone, Debug, Serialize, Deserialize, db::Json)]
#[serde(transparent)]
pub struct Credential(pub WebauthnPasskey);

impl Credential {
    /// The credential id as the base64url string stored in `passkeys.credential_id`.
    pub fn id(&self) -> String {
        Self::encode_id(self.0.cred_id())
    }

    /// A raw credential id as the base64url string stored in `passkeys.credential_id`.
    pub fn encode_id(id: &[u8]) -> String {
        URL_SAFE_NO_PAD.encode(id)
    }
}

#[model]
pub struct Passkey {
    pub id: u64,
    pub user_id: u64,
    pub name: String,
    pub credential_id: String,
    #[serde(skip)]
    pub credential: Encrypted<Credential>,
    pub last_used_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

impl Passkey {
    /// Stores the authenticator's new signature counter and when the passkey was last used.
    pub async fn record_use(mut self, result: &AuthenticationResult) -> laravel::Result<()> {
        let mut credential = self.credential.0.clone();
        credential.update_credential(result);

        update!(self {
            credential: Credential(credential),
            last_used_at: laravel::now()
        })
        .await?;

        Ok(())
    }
}

#[factory(Passkey)]
pub struct PasskeyFactory;

impl PasskeyFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Passkey> {
        let credential = Credential(fake_passkey(laravel::str::random(32).as_bytes()));

        create!(Passkey {
            user: User::factory(),
            name: fake.word(),
            credential_id: credential.id(),
            credential: credential,
        })
    }
}

/// A well-formed passkey, deserialized from the shape `webauthn-rs` serializes: it carries a valid P-256 public key but no private key.
fn fake_passkey(id: &[u8]) -> WebauthnPasskey {
    serde_json::from_value(json!({ "cred": {
        "cred_id": URL_SAFE_NO_PAD.encode(id),
        "cred": {
            "type_": "ES256",
            "key": { "EC_EC2": {
                "curve": "SECP256R1",
                "x": [194,126,127,109,252,23,131,21,252,6,223,99,44,254,140,27,230,17,94,5,133,28,104,41,144,69,171,149,161,26,200,243],
                "y": [143,123,183,156,24,178,21,248,117,159,162,69,171,52,188,252,26,59,6,47,103,92,19,58,117,103,249,0,219,8,95,196]
            } }
        },
        "counter": 0,
        "transports": null,
        "user_verified": true,
        "backup_eligible": false,
        "backup_state": false,
        "registration_policy": "required",
        "extensions": { "cred_protect": "NotRequested", "hmac_create_secret": "NotRequested" },
        "attestation": { "data": "None", "metadata": "None" },
        "attestation_format": "None"
    }}))
    .expect("the fake credential has the shape of a serialized passkey")
}
