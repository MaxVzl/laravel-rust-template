use laravel::db;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

use app::models::{Passkey, User};
use app::webauthn::{human_diff, user_handle};

#[laravel::test]
async fn user_handles_are_stable_uuids(_app: Application) {
    assert_eq!(user_handle(1), user_handle(1));
    assert_ne!(user_handle(1), user_handle(2));
}

#[laravel::test]
async fn human_diff_formats_relative_times(app: Application) {
    app.freeze_time();
    let now: Timestamp = laravel::now().into();

    assert_eq!(human_diff(now), "just now");
    assert_eq!(human_diff(now.minus(5.minutes())), "5 minutes ago");
    assert_eq!(human_diff(now.minus(2.hours())), "2 hours ago");
    assert_eq!(human_diff(now.minus(3.days())), "3 days ago");
}

#[laravel::test]
async fn the_credential_is_encrypted_at_rest(_app: Application) -> laravel::Result<()> {
    let passkey = Passkey::factory().create().await?;

    let stored: String = db::query!("SELECT credential FROM passkeys WHERE id = {passkey.id}")
        .scalar::<String>()
        .await?
        .expect("the passkey row exists");

    assert!(!stored.contains(&passkey.credential_id));

    Ok(())
}

#[laravel::test]
async fn passkeys_are_deleted_with_their_user(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    Passkey::factory().for_(Passkey::user, &user).create().await?;

    user.delete().await?;

    let remaining = db::query!("SELECT COUNT(*) FROM passkeys").scalar::<i64>().await?;
    assert_eq!(remaining, Some(0));

    Ok(())
}

#[laravel::test]
async fn the_relying_party_is_built_from_the_app_url(_app: Application) {
    app::webauthn::webauthn().expect("APP_URL is a valid relying party origin");
}

#[laravel::test]
async fn the_stored_credential_id_matches_the_credential(_app: Application) -> laravel::Result<()> {
    let passkey = Passkey::factory().create().await?;
    let stored = passkey.fresh().await?.expect("the passkey still exists");

    assert_eq!(stored.credential.id(), stored.credential_id);

    Ok(())
}
