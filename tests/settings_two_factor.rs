use app::models::User;
use app::models::two_factor::{self, TEST_TWO_FACTOR_SECRET};
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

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
        session.assert_authenticated_as(user);
    }

    app.post("/user/confirm-password")
        .with_cookies_from(&session)
        .form([("password", "password")])
        .await
}

async fn fresh(user: &User) -> laravel::Result<User> {
    Ok(user.fresh().await?.expect("the user still exists"))
}

fn secret_of(user: &User) -> &str {
    user.two_factor_secret.as_deref().map(String::as_str).expect("a secret")
}

#[laravel::test]
async fn enabling_generates_an_unconfirmed_secret(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;
    let confirmed = confirmed_session(&app, &user).await;

    app.post("/user/two-factor-authentication")
        .with_cookies_from(&confirmed)
        .from("/settings/security")
        .await
        .assert_redirect_to("/settings/security");

    let user = fresh(&user).await?;
    assert!(user.two_factor_secret.is_some());
    assert_eq!(
        user.two_factor_recovery_codes.as_ref().map(|codes| codes.len()),
        Some(8)
    );
    assert!(user.two_factor_confirmed_at.is_none());

    Ok(())
}

#[laravel::test]
async fn enabling_twice_keeps_a_confirmed_secret(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory().with_two_factor() { password: "password" }).await?;
    let confirmed = confirmed_session(&app, &user).await;

    app.post("/user/two-factor-authentication")
        .with_cookies_from(&confirmed)
        .from("/settings/security")
        .await
        .assert_redirect_to("/settings/security");

    let user = fresh(&user).await?;
    assert_eq!(secret_of(&user), TEST_TWO_FACTOR_SECRET);
    assert!(user.two_factor_confirmed_at.is_some());

    Ok(())
}

#[laravel::test]
async fn the_qr_code_and_secret_key_are_returned_as_json(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;
    let confirmed = confirmed_session(&app, &user).await;

    app.post("/user/two-factor-authentication")
        .with_cookies_from(&confirmed)
        .await;
    let user = fresh(&user).await?;

    let qr = app
        .get("/user/two-factor-qr-code")
        .with_cookies_from(&confirmed)
        .header("accept", "application/json")
        .await;
    qr.assert_ok();
    let json = qr.json();
    assert!(json["svg"].as_str().unwrap().starts_with("<svg"));
    assert!(json["url"].as_str().unwrap().starts_with("otpauth://totp/"));

    app.get("/user/two-factor-secret-key")
        .with_cookies_from(&confirmed)
        .header("accept", "application/json")
        .await
        .assert_ok()
        .assert_json_path("secretKey", secret_of(&user));

    Ok(())
}

#[laravel::test]
async fn a_valid_code_confirms_two_factor(app: Application) -> laravel::Result<()> {
    app.freeze_time();
    let user = create!(User::factory() { password: "password" }).await?;
    let confirmed = confirmed_session(&app, &user).await;
    app.post("/user/two-factor-authentication")
        .with_cookies_from(&confirmed)
        .await;
    let user = fresh(&user).await?;
    let code = two_factor::current_code(secret_of(&user));

    app.post("/user/confirmed-two-factor-authentication")
        .with_cookies_from(&confirmed)
        .from("/settings/security")
        .form([("code", code.as_str())])
        .await
        .assert_redirect_to("/settings/security");

    assert!(fresh(&user).await?.two_factor_confirmed_at.is_some());

    Ok(())
}

#[laravel::test]
async fn a_wrong_code_is_reported_in_its_error_bag(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;
    let confirmed = confirmed_session(&app, &user).await;
    app.post("/user/two-factor-authentication")
        .with_cookies_from(&confirmed)
        .await;

    app.post("/user/confirmed-two-factor-authentication")
        .with_cookies_from(&confirmed)
        .from("/settings/security")
        .form([("code", "000000")])
        .await
        .assert_invalid_in("confirmTwoFactorAuthentication", &["code"]);

    assert!(fresh(&user).await?.two_factor_confirmed_at.is_none());

    Ok(())
}

#[laravel::test]
async fn recovery_codes_can_be_listed_and_regenerated(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory().with_two_factor() { password: "password" }).await?;
    let confirmed = confirmed_session(&app, &user).await;
    let old = user.two_factor_recovery_codes.as_ref().unwrap().to_vec();

    app.get("/user/two-factor-recovery-codes")
        .with_cookies_from(&confirmed)
        .header("accept", "application/json")
        .await
        .assert_ok()
        .assert_json_count(8);

    app.post("/user/two-factor-recovery-codes")
        .with_cookies_from(&confirmed)
        .from("/settings/security")
        .await
        .assert_redirect_to("/settings/security");

    let new = fresh(&user).await?.two_factor_recovery_codes.unwrap().to_vec();
    assert_eq!(new.len(), 8);
    assert!(new.iter().all(|code| !old.contains(code)));

    Ok(())
}

#[laravel::test]
async fn disabling_clears_two_factor(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory().with_two_factor() { password: "password" }).await?;
    let confirmed = confirmed_session(&app, &user).await;

    app.delete("/user/two-factor-authentication")
        .with_cookies_from(&confirmed)
        .from("/settings/security")
        .await
        .assert_redirect_to("/settings/security");

    let user = fresh(&user).await?;
    assert!(user.two_factor_secret.is_none());
    assert!(user.two_factor_recovery_codes.is_none());
    assert!(user.two_factor_confirmed_at.is_none());

    Ok(())
}

#[laravel::test]
async fn re_enabling_after_disable_rotates_the_secret(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory().with_two_factor() { password: "password" }).await?;
    let confirmed = confirmed_session(&app, &user).await;

    app.delete("/user/two-factor-authentication")
        .with_cookies_from(&confirmed)
        .await;
    app.post("/user/two-factor-authentication")
        .with_cookies_from(&confirmed)
        .await;

    let user = fresh(&user).await?;
    assert_ne!(secret_of(&user), TEST_TWO_FACTOR_SECRET);
    assert!(user.two_factor_confirmed_at.is_none());

    Ok(())
}

#[laravel::test]
async fn json_requests_without_a_recent_confirmation_get_423(app: Application) -> laravel::Result<()> {
    let user = User::factory().with_two_factor().create().await?;

    app.get("/user/two-factor-qr-code")
        .acting_as(&user)
        .header("accept", "application/json")
        .await
        .assert_status(423);

    Ok(())
}

#[laravel::test]
async fn browser_requests_without_a_recent_confirmation_are_redirected(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/user/two-factor-authentication")
        .acting_as(&user)
        .await
        .assert_redirect_to("/user/confirm-password");

    Ok(())
}

#[laravel::test]
async fn the_security_page_shares_two_factor_state(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;
    let confirmed = confirmed_session(&app, &user).await;

    app.get("/settings/security")
        .with_cookies_from(&confirmed)
        .await
        .assert_inertia()
        .component("settings/security")
        .equals("canManageTwoFactor", true)
        .equals("twoFactorEnabled", false)
        .equals("requiresConfirmation", true)
        .equals("passwordRules", "minlength: 8;");

    let user = create!(User::factory().with_two_factor() { password: "password" }).await?;
    let confirmed = confirmed_session(&app, &user).await;

    app.get("/settings/security")
        .with_cookies_from(&confirmed)
        .await
        .assert_inertia()
        .equals("twoFactorEnabled", true);

    Ok(())
}
