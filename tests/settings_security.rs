use app::models::User;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

async fn confirmed_session(app: &Application, user: &User) -> TestResponse {
    let login = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;

    app.post("/user/confirm-password")
        .with_cookies_from(&login)
        .form([("password", "password")])
        .await
}

#[laravel::test]
async fn the_security_page_requires_a_recent_confirmation(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/settings/security")
        .acting_as(&user)
        .await
        .assert_redirect_to("/user/confirm-password");

    Ok(())
}

#[laravel::test]
async fn the_security_page_renders_after_confirmation(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;
    let confirmed = confirmed_session(&app, &user).await;

    app.get("/settings/security")
        .with_cookies_from(&confirmed)
        .await
        .assert_inertia()
        .component("settings/security")
        .equals("passwordRules", "minlength: 8;");

    Ok(())
}

#[laravel::test]
async fn password_can_be_updated(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;
    let confirmed = confirmed_session(&app, &user).await;

    app.put("/settings/password")
        .with_cookies_from(&confirmed)
        .from("/settings/security")
        .form([
            ("current_password", "password"),
            ("password", "new-password"),
            ("password_confirmation", "new-password"),
        ])
        .follow_redirects()
        .await
        .assert_ok()
        .assert_inertia()
        .component("settings/security")
        .flash("toast.type", "success")
        .flash("toast.message", "Password updated.");

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "new-password")])
        .await
        .assert_redirect_to("/dashboard")
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn the_current_password_must_match(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;
    let confirmed = confirmed_session(&app, &user).await;

    app.put("/settings/password")
        .with_cookies_from(&confirmed)
        .from("/settings/security")
        .form([
            ("current_password", "wrong-password"),
            ("password", "new-password"),
            ("password_confirmation", "new-password"),
        ])
        .await
        .assert_invalid(&["current_password"]);

    Ok(())
}
