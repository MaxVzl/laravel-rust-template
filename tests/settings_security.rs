use app::models::Passkey;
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

#[laravel::test]
async fn the_security_page_lists_the_users_passkeys(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;
    Passkey::factory().for_(Passkey::user, &user).count(2).create().await?;
    Passkey::factory().create().await?;
    let confirmed = confirmed_session(&app, &user).await;

    app.get("/settings/security")
        .with_cookies_from(&confirmed)
        .await
        .assert_inertia()
        .component("settings/security")
        .equals("canManagePasskeys", true)
        .has_count("passkeys", 2)
        .first("passkeys", |passkey| {
            passkey
                .has("id")
                .has("name")
                .equals("authenticator", serde_json::Value::Null)
                .has("created_at_diff")
                .equals("last_used_at_diff", serde_json::Value::Null)
                .missing("credential")
                .missing("credential_id")
        });

    Ok(())
}
