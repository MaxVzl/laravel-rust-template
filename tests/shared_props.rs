use laravel::testing::prelude::*;
use serde_json::json;

use app::models::User;

#[laravel::test]
async fn guests_share_a_null_user(app: Application) {
    app.get("/")
        .await
        .assert_inertia()
        .equals("auth.user", json!(null))
        .equals("sidebarOpen", true);
}

#[laravel::test]
async fn the_logged_in_user_is_shared_without_secrets(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("auth.user.email", user.email.as_str())
        .missing("auth.user.password")
        .equals("auth.user.two_factor_enabled", false)
        .missing("auth.user.remember_token");

    Ok(())
}

#[laravel::test]
async fn two_factor_state_is_shared_without_secrets(app: Application) -> laravel::Result<()> {
    let user = User::factory().with_two_factor().create().await?;

    app.get("/")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("auth.user.two_factor_enabled", true)
        .missing("auth.user.two_factor_secret")
        .missing("auth.user.two_factor_recovery_codes");

    Ok(())
}

#[laravel::test]
async fn a_closed_sidebar_cookie_is_shared(app: Application) {
    app.get("/")
        .header("cookie", "sidebar_state=false")
        .await
        .assert_inertia()
        .equals("sidebarOpen", false);
}
