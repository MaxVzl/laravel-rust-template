use app::models::User;
use app::models::two_factor::{TEST_TWO_FACTOR_SECRET, current_code};
use laravel::model::{create, update};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

async fn log_in(app: &Application, user: &User, remember: bool) -> TestResponse {
    let mut form = vec![("email", user.email.as_str()), ("password", "password")];
    if remember {
        form.push(("remember", "on"));
    }

    app.post("/login").form(form).await
}

async fn challenge(app: &Application, login: &TestResponse, field: &str, value: &str) -> TestResponse {
    app.post("/two-factor-challenge")
        .with_cookies_from(login)
        .form([(field, value)])
        .await
}

#[laravel::test]
async fn users_without_two_factor_log_in_directly(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    log_in(&app, &user, false)
        .await
        .assert_redirect_to("/dashboard")
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn two_factor_users_are_sent_to_the_challenge(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory().with_two_factor() { password: "password" }).await?;

    log_in(&app, &user, false)
        .await
        .assert_redirect_to("/two-factor-challenge")
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn the_challenge_page_renders(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory().with_two_factor() { password: "password" }).await?;
    let login = log_in(&app, &user, false).await;

    app.get("/two-factor-challenge")
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .component("auth/two-factor-challenge");

    Ok(())
}

#[laravel::test]
async fn the_challenge_without_a_pending_login_redirects_to_login(app: Application) {
    app.get("/two-factor-challenge").await.assert_redirect_to("/login");

    app.post("/two-factor-challenge")
        .form([("code", "123456")])
        .await
        .assert_redirect_to("/login");
}

#[laravel::test]
async fn a_valid_code_logs_the_user_in(app: Application) -> laravel::Result<()> {
    app.freeze_time();
    let user = create!(User::factory().with_two_factor() { password: "password" }).await?;
    let login = log_in(&app, &user, false).await;

    challenge(&app, &login, "code", &current_code(TEST_TWO_FACTOR_SECRET))
        .await
        .assert_redirect_to("/dashboard")
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn a_wrong_code_is_rejected(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory().with_two_factor() { password: "password" }).await?;
    let login = log_in(&app, &user, false).await;

    challenge(&app, &login, "code", "000000")
        .await
        .assert_invalid(&["code"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn a_replayed_code_is_rejected(app: Application) -> laravel::Result<()> {
    app.freeze_time();
    let user = create!(User::factory().with_two_factor() { password: "password" }).await?;
    let code = current_code(TEST_TWO_FACTOR_SECRET);

    let login = log_in(&app, &user, false).await;
    let session = challenge(&app, &login, "code", &code).await;
    session.assert_authenticated_as(&user);
    app.post("/logout").with_cookies_from(&session).await;

    let login = log_in(&app, &user, false).await;
    challenge(&app, &login, "code", &code)
        .await
        .assert_invalid(&["code"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn a_recovery_code_logs_in_once_and_is_replaced(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory().with_two_factor() { password: "password" }).await?;
    let codes = user.two_factor_recovery_codes.as_deref().cloned().expect("codes");

    let login = log_in(&app, &user, false).await;
    let session = challenge(&app, &login, "recovery_code", &codes[0]).await;
    session.assert_authenticated_as(&user);
    app.post("/logout").with_cookies_from(&session).await;

    let fresh = user.fresh().await?.expect("the user still exists");
    let remaining = fresh.two_factor_recovery_codes.as_deref().cloned().expect("codes");
    assert_eq!(remaining.len(), 8);
    assert!(!remaining.contains(&codes[0]));

    let login = log_in(&app, &user, false).await;
    challenge(&app, &login, "recovery_code", &codes[0])
        .await
        .assert_invalid(&["recovery_code"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn the_challenge_is_throttled_after_five_failures(app: Application) -> laravel::Result<()> {
    app.freeze_time();
    let user = create!(User::factory().with_two_factor() { password: "password" }).await?;
    let login = log_in(&app, &user, false).await;

    for _ in 0..5 {
        challenge(&app, &login, "code", "000000")
            .await
            .assert_invalid(&["code"]);
    }

    challenge(&app, &login, "code", &current_code(TEST_TWO_FACTOR_SECRET))
        .await
        .assert_invalid(&["code"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn remember_is_carried_through_the_challenge(app: Application) -> laravel::Result<()> {
    app.freeze_time();
    let user = create!(User::factory().with_two_factor() { password: "password" }).await?;
    let login = log_in(&app, &user, true).await;

    challenge(&app, &login, "code", &current_code(TEST_TWO_FACTOR_SECRET))
        .await
        .assert_authenticated_as(&user)
        .assert_cookie_present("remember_web");

    Ok(())
}

#[laravel::test]
async fn the_challenge_throttle_is_per_user_not_per_ip(app: Application) -> laravel::Result<()> {
    app.freeze_time();
    let user = create!(User::factory().with_two_factor() { password: "password" }).await?;
    let login = log_in(&app, &user, false).await;

    for _ in 0..5 {
        challenge(&app, &login, "code", "000000")
            .await
            .assert_invalid(&["code"]);
    }

    let login = log_in(&app, &user, false).await;

    app.post("/two-factor-challenge")
        .with_ip([203, 0, 113, 7])
        .with_cookies_from(&login)
        .form([("code", current_code(TEST_TWO_FACTOR_SECRET))])
        .await
        .assert_invalid(&["code"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn invalid_codes_use_the_fortify_messages(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory().with_two_factor() { password: "password" }).await?;
    let login = log_in(&app, &user, false).await;

    challenge(&app, &login, "code", "000000")
        .await
        .assert_invalid_messages(&[("code", "The provided two factor authentication code was invalid.")]);

    challenge(&app, &login, "recovery_code", "not-a-code")
        .await
        .assert_invalid_messages(&[("recovery_code", "The provided two factor recovery code was invalid.")]);

    Ok(())
}

#[laravel::test]
async fn disabling_two_factor_cancels_a_pending_login(app: Application) -> laravel::Result<()> {
    let mut user = create!(User::factory().with_two_factor() { password: "password" }).await?;
    let login = log_in(&app, &user, false).await;

    update!(user {
        two_factor_secret: None,
        two_factor_recovery_codes: None,
        two_factor_confirmed_at: None
    })
    .await?;

    app.get("/two-factor-challenge")
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/login");

    challenge(&app, &login, "code", "000000")
        .await
        .assert_redirect_to("/login")
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn the_challenge_redirects_to_the_intended_page(app: Application) -> laravel::Result<()> {
    app.freeze_time();
    let user = create!(User::factory().with_two_factor() { password: "password" }).await?;

    let guest = app.get("/settings/profile").await;
    guest.assert_redirect_to("/login");

    let login = app
        .post("/login")
        .with_cookies_from(&guest)
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;
    login.assert_redirect_to("/two-factor-challenge");

    challenge(&app, &login, "code", &current_code(TEST_TWO_FACTOR_SECRET))
        .await
        .assert_redirect_to("/settings/profile")
        .assert_authenticated_as(&user);

    Ok(())
}
