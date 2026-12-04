mod support;

use app::models::{Passkey, User};
use laravel::db;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

use support::Authenticator;

async fn confirmed_session(app: &Application, user: &User) -> TestResponse {
    app.freeze_time();
    let session = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;

    app.post("/user/confirm-password")
        .with_cookies_from(&session)
        .form([("password", "password")])
        .await
}

async fn registration_options(app: &Application, session: &TestResponse) -> Value {
    let response = app
        .get("/user/passkeys/options")
        .with_cookies_from(session)
        .header("accept", "application/json")
        .await;
    response.assert_ok();

    response.json()["options"].clone()
}

async fn passkey_count() -> laravel::Result<i64> {
    Ok(db::query!("SELECT COUNT(*) FROM passkeys")
        .scalar::<i64>()
        .await?
        .unwrap_or_default())
}

#[laravel::test]
async fn registration_options_are_wrapped_and_exclude_existing_credentials(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;
    let existing = Passkey::factory().for_(Passkey::user, &user).create().await?;
    let session = confirmed_session(&app, &user).await;

    let options = registration_options(&app, &session).await;

    assert!(options["challenge"].is_string());
    assert_eq!(options["authenticatorSelection"]["residentKey"], "required");
    assert_eq!(options["authenticatorSelection"]["userVerification"], "required");
    let excluded: Vec<&str> = options["excludeCredentials"]
        .as_array()
        .expect("excluded credentials")
        .iter()
        .filter_map(|credential| credential["id"].as_str())
        .collect();
    assert_eq!(excluded, [existing.credential_id.as_str()]);

    Ok(())
}

#[laravel::test]
async fn passkey_registration_is_throttled(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;
    let session = confirmed_session(&app, &user).await;

    for _ in 0..10 {
        registration_options(&app, &session).await;
    }

    app.get("/user/passkeys/options")
        .with_cookies_from(&session)
        .header("accept", "application/json")
        .await
        .assert_too_many_requests();

    Ok(())
}

#[laravel::test]
async fn a_passkey_can_be_registered(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;
    let session = confirmed_session(&app, &user).await;
    let options = registration_options(&app, &session).await;
    let credential = Authenticator::new().register(&options);

    app.post("/user/passkeys")
        .with_cookies_from(&session)
        .header("accept", "application/json")
        .json(json!({ "name": "MacBook", "credential": credential }))
        .await
        .assert_ok()
        .assert_json(json!({}));

    let passkeys = user.passkeys().get().await?;
    assert_eq!(passkeys.len(), 1);
    assert_eq!(passkeys[0].name, "MacBook");
    assert_eq!(passkeys[0].credential_id, credential["id"].as_str().unwrap());

    Ok(())
}

#[laravel::test]
async fn an_invalid_registration_is_rejected(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;
    let session = confirmed_session(&app, &user).await;
    registration_options(&app, &session).await;

    app.post("/user/passkeys")
        .with_cookies_from(&session)
        .header("accept", "application/json")
        .json(json!({ "name": "MacBook", "credential": { "id": "bogus" } }))
        .await
        .assert_unprocessable()
        .assert_json_path("message", "The passkey could not be verified.");

    assert_eq!(passkey_count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn a_registration_cannot_be_replayed(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;
    let session = confirmed_session(&app, &user).await;
    let mut authenticator = Authenticator::new();
    let register = |credential: &Value| {
        app.post("/user/passkeys")
            .with_cookies_from(&session)
            .header("accept", "application/json")
            .json(json!({ "name": "MacBook", "credential": credential }))
    };

    let abandoned = authenticator.register(&registration_options(&app, &session).await);
    register(&json!({ "id": "bogus" })).await.assert_unprocessable();
    register(&abandoned).await.assert_unprocessable();
    assert_eq!(passkey_count().await?, 0);

    let credential = authenticator.register(&registration_options(&app, &session).await);
    register(&credential).await.assert_ok();
    register(&credential)
        .await
        .assert_unprocessable()
        .assert_json_path("message", "The passkey could not be verified.");

    let other = create!(User::factory() { password: "password" }).await?;
    let without_options = confirmed_session(&app, &other).await;
    app.post("/user/passkeys")
        .with_cookies_from(&without_options)
        .header("accept", "application/json")
        .json(json!({ "name": "MacBook", "credential": credential }))
        .await
        .assert_unprocessable();

    assert_eq!(passkey_count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn a_name_is_required(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;
    let session = confirmed_session(&app, &user).await;
    let credential = Authenticator::new().register(&registration_options(&app, &session).await);

    app.post("/user/passkeys")
        .with_cookies_from(&session)
        .header("accept", "application/json")
        .json(json!({ "name": "", "credential": credential }))
        .await
        .assert_invalid(&["name"]);

    app.post("/user/passkeys")
        .with_cookies_from(&session)
        .header("accept", "application/json")
        .json(json!({ "name": "a".repeat(256), "credential": credential }))
        .await
        .assert_invalid(&["name"]);

    assert_eq!(passkey_count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn users_can_delete_their_passkeys(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;
    let passkey = Passkey::factory().for_(Passkey::user, &user).create().await?;
    let session = confirmed_session(&app, &user).await;

    app.delete(format!("/user/passkeys/{}", passkey.id))
        .with_cookies_from(&session)
        .from("/settings/security")
        .await
        .assert_redirect_to("/settings/security");

    assert_eq!(passkey_count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn users_cannot_delete_someone_elses_passkey(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;
    let passkey = Passkey::factory().create().await?;
    let session = confirmed_session(&app, &user).await;

    app.delete(format!("/user/passkeys/{}", passkey.id))
        .with_cookies_from(&session)
        .from("/settings/security")
        .await
        .assert_not_found();

    assert!(passkey.fresh().await?.is_some());

    Ok(())
}

#[laravel::test]
async fn management_requires_a_recent_password_confirmation(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let passkey = Passkey::factory().for_(Passkey::user, &user).create().await?;

    app.get("/user/passkeys/options")
        .acting_as(&user)
        .header("accept", "application/json")
        .await
        .assert_status(423);

    app.delete(format!("/user/passkeys/{}", passkey.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/user/confirm-password");

    assert!(passkey.fresh().await?.is_some());

    Ok(())
}
