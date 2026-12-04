mod support;

use app::models::two_factor::{self, TEST_TWO_FACTOR_SECRET};
use app::models::{Passkey, User};
use app::webauthn::user_handle;
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::testing::{TestRequest, TestResponse};
use serde_json::{Value, json};

use support::Authenticator;

const UNVERIFIED: &str = "The passkey could not be verified.";

async fn confirmed_session(app: &Application, user: &User) -> TestResponse {
    app.freeze_time();
    let mut session = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;

    if user.has_two_factor_enabled() {
        session = app
            .post("/two-factor-challenge")
            .with_cookies_from(&session)
            .form([("code", two_factor::current_code(TEST_TWO_FACTOR_SECRET))])
            .await;
    }

    app.post("/user/confirm-password")
        .with_cookies_from(&session)
        .form([("password", "password")])
        .await
}

/// Registers a passkey for `user` with `authenticator`, through the settings endpoints.
async fn register(app: &Application, user: &User, authenticator: &mut Authenticator) {
    let session = confirmed_session(app, user).await;
    let options = app
        .get("/user/passkeys/options")
        .with_cookies_from(&session)
        .header("accept", "application/json")
        .await
        .json()["options"]
        .clone();

    app.post("/user/passkeys")
        .with_cookies_from(&session)
        .header("accept", "application/json")
        .json(json!({ "name": "MacBook", "credential": authenticator.register(&options) }))
        .await
        .assert_ok();
}

async fn login_options(app: &Application) -> TestResponse {
    app.get("/passkeys/login/options")
        .header("accept", "application/json")
        .await
}

fn post_credential(app: &Application, uri: &str, session: &TestResponse, credential: &Value) -> TestRequest {
    app.post(uri)
        .with_cookies_from(session)
        .header("accept", "application/json")
        .json(json!({ "credential": credential }))
}

fn allowed_ids(options: &Value) -> Vec<String> {
    let mut ids: Vec<String> = options["allowCredentials"]
        .as_array()
        .expect("allowed credentials")
        .iter()
        .filter_map(|credential| credential["id"].as_str().map(String::from))
        .collect();
    ids.sort();

    ids
}

#[laravel::test]
async fn login_options_are_returned_for_guests(app: Application) -> laravel::Result<()> {
    let response = login_options(&app).await;

    response.assert_ok();
    assert!(response.json()["options"]["challenge"].is_string());

    Ok(())
}

#[laravel::test]
async fn a_passkey_logs_the_user_in_without_two_factor(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory().with_two_factor() { password: "password" }).await?;
    let mut authenticator = Authenticator::new();
    register(&app, &user, &mut authenticator).await;

    let options = login_options(&app).await;
    let credential = authenticator.authenticate(&options.json()["options"]);

    let response = post_credential(&app, "/passkeys/login", &options, &credential).await;

    response.assert_ok().assert_authenticated_as(&user);
    assert_eq!(response.json()["redirect"], laravel::url::to("/dashboard"));
    let passkey = &user.passkeys().get().await?[0];
    assert!(passkey.last_used_at.is_some());

    Ok(())
}

#[laravel::test]
async fn an_unknown_credential_is_rejected(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    let mut stranger = Authenticator::new();
    let session = confirmed_session(&app, &user).await;
    let registration = app
        .get("/user/passkeys/options")
        .with_cookies_from(&session)
        .header("accept", "application/json")
        .await;
    stranger.register(&registration.json()["options"]);

    let options = login_options(&app).await;
    let credential = stranger.authenticate(&options.json()["options"]);
    post_credential(&app, "/passkeys/login", &options, &credential)
        .await
        .assert_unprocessable()
        .assert_json_path("message", UNVERIFIED)
        .assert_guest();

    let mut deleted = Authenticator::new();
    register(&app, &user, &mut deleted).await;
    user.passkeys().get().await?.remove(0).delete().await?;

    let options = login_options(&app).await;
    let credential = deleted.authenticate(&options.json()["options"]);
    post_credential(&app, "/passkeys/login", &options, &credential)
        .await
        .assert_unprocessable()
        .assert_json_path("message", UNVERIFIED)
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn a_credential_must_match_its_user_handle(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;
    let other = User::factory().create().await?;
    let mut authenticator = Authenticator::new();
    register(&app, &user, &mut authenticator).await;

    let options = login_options(&app).await;
    let mut credential = authenticator.authenticate(&options.json()["options"]);
    credential["response"]["userHandle"] = json!(URL_SAFE_NO_PAD.encode(user_handle(other.id).as_bytes()));

    post_credential(&app, "/passkeys/login", &options, &credential)
        .await
        .assert_unprocessable()
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn a_login_cannot_be_replayed(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;
    let mut authenticator = Authenticator::new();
    register(&app, &user, &mut authenticator).await;

    let options = login_options(&app).await;
    let credential = authenticator.authenticate(&options.json()["options"]);

    app.post("/passkeys/login")
        .header("accept", "application/json")
        .json(json!({ "credential": credential }))
        .await
        .assert_unprocessable()
        .assert_json_path("message", UNVERIFIED)
        .assert_guest();

    post_credential(&app, "/passkeys/login", &options, &json!({ "id": "bogus" }))
        .await
        .assert_unprocessable();
    post_credential(&app, "/passkeys/login", &options, &credential)
        .await
        .assert_unprocessable()
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn passkey_login_is_throttled(app: Application) -> laravel::Result<()> {
    for _ in 0..10 {
        login_options(&app).await.assert_ok();
    }

    login_options(&app).await.assert_too_many_requests();

    Ok(())
}

#[laravel::test]
async fn passkey_confirmation_is_throttled(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let options = || {
        app.get("/user/confirm-password/passkey/options")
            .acting_as(&user)
            .header("accept", "application/json")
    };

    for _ in 0..10 {
        options().await.assert_ok();
    }

    options().await.assert_too_many_requests();

    Ok(())
}

#[laravel::test]
async fn confirmation_options_list_only_the_users_credentials(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let mine = Passkey::factory().for_(Passkey::user, &user).count(2).create().await?;
    Passkey::factory().create().await?;

    let response = app
        .get("/user/confirm-password/passkey/options")
        .acting_as(&user)
        .header("accept", "application/json")
        .await;

    response.assert_ok();
    let mut expected: Vec<String> = mine.iter().map(|passkey| passkey.credential_id.clone()).collect();
    expected.sort();
    assert_eq!(allowed_ids(&response.json()["options"]), expected);

    Ok(())
}

#[laravel::test]
async fn a_passkey_confirms_the_password(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;
    let mut authenticator = Authenticator::new();
    register(&app, &user, &mut authenticator).await;

    let login = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;
    let blocked = app.get("/settings/security").with_cookies_from(&login).await;
    blocked.assert_redirect_to("/user/confirm-password");

    let options = app
        .get("/user/confirm-password/passkey/options")
        .with_cookies_from(&blocked)
        .header("accept", "application/json")
        .await;
    let credential = authenticator.authenticate(&options.json()["options"]);

    let confirmed = post_credential(&app, "/user/confirm-password/passkey", &options, &credential).await;
    confirmed.assert_ok();
    assert_eq!(confirmed.json()["redirect"], laravel::url::to("/settings/security"));

    app.get("/settings/security")
        .with_cookies_from(&confirmed)
        .await
        .assert_ok();
    assert!(user.passkeys().get().await?[0].last_used_at.is_some());

    Ok(())
}

#[laravel::test]
async fn another_users_passkey_cannot_confirm(app: Application) -> laravel::Result<()> {
    let owner = create!(User::factory() { password: "password" }).await?;
    let mut authenticator = Authenticator::new();
    register(&app, &owner, &mut authenticator).await;

    let user = create!(User::factory() { password: "password" }).await?;
    Passkey::factory().for_(Passkey::user, &user).create().await?;
    let login = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;

    let options = app
        .get("/user/confirm-password/passkey/options")
        .with_cookies_from(&login)
        .header("accept", "application/json")
        .await;
    let credential = authenticator.authenticate(&options.json()["options"]);

    let refused = post_credential(&app, "/user/confirm-password/passkey", &options, &credential).await;
    refused.assert_unprocessable().assert_json_path("message", UNVERIFIED);

    app.get("/settings/security")
        .with_cookies_from(&refused)
        .await
        .assert_redirect_to("/user/confirm-password");

    Ok(())
}
