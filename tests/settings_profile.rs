use app::models::User;
use laravel::auth::VerificationEmail;
use laravel::mail;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn settings_redirects_to_the_profile(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/settings")
        .acting_as(&user)
        .await
        .assert_redirect_to("/settings/profile");

    Ok(())
}

#[laravel::test]
async fn the_profile_page_renders(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/settings/profile")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("settings/profile")
        .equals("mustVerifyEmail", true)
        .equals("auth.user.email", user.email.as_str());

    Ok(())
}

#[laravel::test]
async fn guests_cannot_see_the_profile(app: Application) -> laravel::Result<()> {
    app.get("/settings/profile").await.assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn profile_can_be_updated(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    app.patch("/settings/profile")
        .acting_as(&user)
        .form([("name", "Taylor Otwell"), ("email", "Taylor@Example.com")])
        .follow_redirects()
        .await
        .assert_ok()
        .assert_inertia()
        .component("settings/profile")
        .flash("toast.type", "success")
        .flash("toast.message", "Profile updated.");

    let user = user.fresh().await?.expect("user exists");
    assert_eq!(user.name, "Taylor Otwell");
    assert_eq!(user.email, "taylor@example.com");
    assert!(user.email_verified_at.is_none());
    assert_eq!(mail.queued::<VerificationEmail>().len(), 1);

    Ok(())
}

#[laravel::test]
async fn unchanged_email_stays_verified(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    app.patch("/settings/profile")
        .acting_as(&user)
        .form([("name", "Taylor Otwell"), ("email", user.email.as_str())])
        .await
        .assert_redirect_to("/settings/profile");

    let user = user.fresh().await?.expect("user exists");
    assert_eq!(user.name, "Taylor Otwell");
    assert!(user.email_verified_at.is_some());
    assert!(mail.queued::<VerificationEmail>().is_empty());

    Ok(())
}

#[laravel::test]
async fn email_cannot_be_changed_to_a_taken_one(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let other = User::factory().create().await?;
    let user = User::factory().create().await?;

    app.patch("/settings/profile")
        .acting_as(&user)
        .from("/settings/profile")
        .form([("name", "Taylor"), ("email", other.email.as_str())])
        .await
        .assert_invalid(&["email"]);

    let unchanged = user.fresh().await?.expect("user exists");
    assert_eq!(unchanged.email, user.email);
    assert!(mail.queued::<VerificationEmail>().is_empty());

    Ok(())
}

#[laravel::test]
async fn users_can_delete_their_account(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    app.delete("/settings/profile")
        .acting_as(&user)
        .form([("password", "password")])
        .await
        .assert_redirect_to("/")
        .assert_guest();

    assert!(user.fresh().await?.is_none());

    Ok(())
}

#[laravel::test]
async fn a_wrong_password_does_not_delete_the_account(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    let login = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;

    app.delete("/settings/profile")
        .with_cookies_from(&login)
        .from("/settings/profile")
        .form([("password", "wrong-password")])
        .await
        .assert_invalid(&["password"])
        .assert_authenticated_as(&user);

    assert!(user.fresh().await?.is_some());

    Ok(())
}
