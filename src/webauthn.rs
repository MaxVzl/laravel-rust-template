use laravel::prelude::Dates;
use laravel::time::Timestamp;
use webauthn_rs::Webauthn;
use webauthn_rs::prelude::{Url, Uuid, WebauthnBuilder};

/// Namespace of the user handles, so a handle never collides with another application's.
const USER_HANDLE_NAMESPACE: Uuid = Uuid::from_u128(0x6f1d_4c1e_9a3b_4e55_8b0e_2d7a_51c3_90ab);

/// The relying party: the host of `APP_URL` is its id, `APP_URL` its origin, and `APP_NAME` its name.
pub fn webauthn() -> laravel::Result<Webauthn> {
    let app = &laravel::config().app;
    let origin = Url::parse(&app.url)?;
    let rp_id = origin
        .host_str()
        .ok_or_else(|| laravel::Error::msg("APP_URL must include a host"))?;

    WebauthnBuilder::new(rp_id, &origin)
        .map_err(|error| laravel::Error::msg(error.to_string()))?
        .rp_name(&app.name)
        .build()
        .map_err(|error| laravel::Error::msg(error.to_string()))
}

/// The stable, opaque identifier an authenticator stores for a user.
pub fn user_handle(user_id: u64) -> Uuid {
    Uuid::new_v5(&USER_HANDLE_NAMESPACE, user_id.to_string().as_bytes())
}

pub fn human_diff(at: Timestamp) -> String {
    at.for_humans()
}
