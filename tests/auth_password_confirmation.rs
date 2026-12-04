use app::models::{Passkey, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_confirm_page_renders(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/user/confirm-password")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("auth/confirm-password");

    Ok(())
}

#[laravel::test]
async fn unconfirmed_users_are_sent_to_confirm(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/settings/security")
        .acting_as(&user)
        .await
        .assert_redirect_to("/user/confirm-password");

    Ok(())
}

#[laravel::test]
async fn confirming_returns_to_the_intended_page(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    let login = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;

    let blocked = app.get("/settings/security").with_cookies_from(&login).await;
    blocked.assert_redirect_to("/user/confirm-password");

    app.post("/user/confirm-password")
        .with_cookies_from(&blocked)
        .form([("password", "password")])
        .await
        .assert_redirect_to("/settings/security");

    Ok(())
}

#[laravel::test]
async fn a_wrong_password_is_rejected(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    app.post("/user/confirm-password")
        .acting_as(&user)
        .from("/user/confirm-password")
        .form([("password", "wrong-password")])
        .await
        .assert_invalid(&["password"]);

    Ok(())
}

#[laravel::test]
async fn a_recent_confirmation_lets_the_user_through(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    let login = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;

    let confirmed = app
        .post("/user/confirm-password")
        .with_cookies_from(&login)
        .form([("password", "password")])
        .await;

    app.get("/settings/security")
        .with_cookies_from(&confirmed)
        .await
        .assert_ok()
        .assert_inertia()
        .component("settings/security");

    Ok(())
}

#[laravel::test]
async fn a_confirmation_expires_after_three_hours(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    let login = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;

    let confirmed = app
        .post("/user/confirm-password")
        .with_cookies_from(&login)
        .form([("password", "password")])
        .await;

    app.travel(10_799.seconds());

    app.get("/settings/security")
        .with_cookies_from(&confirmed)
        .await
        .assert_ok();

    app.travel(2.seconds());

    app.get("/settings/security")
        .with_cookies_from(&confirmed)
        .await
        .assert_redirect_to("/user/confirm-password");

    Ok(())
}

#[laravel::test]
async fn json_requests_get_423_without_remembering_the_url(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    let login = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;

    let blocked = app
        .get("/settings/security")
        .with_cookies_from(&login)
        .header("accept", "application/json")
        .await;
    blocked.assert_status(423);

    app.post("/user/confirm-password")
        .with_cookies_from(&blocked)
        .form([("password", "password")])
        .await
        .assert_redirect_to("/dashboard");

    Ok(())
}

#[laravel::test]
async fn the_confirm_page_shares_whether_the_user_has_passkeys(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/user/confirm-password")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("hasPasskeys", false);

    Passkey::factory().for_(Passkey::user, &user).create().await?;

    app.get("/user/confirm-password")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("hasPasskeys", true);

    Ok(())
}
