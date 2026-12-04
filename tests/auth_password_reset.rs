use app::models::User;
use laravel::auth::ResetPasswordEmail;
use laravel::mail;
use laravel::model::create;
use laravel::testing::prelude::*;

const SENT: &str = "A reset link will be sent if the account exists.";

#[laravel::test]
async fn the_forgot_password_page_renders(app: Application) {
    app.get("/forgot-password")
        .await
        .assert_inertia()
        .component("auth/forgot-password");
}

#[laravel::test]
async fn a_reset_link_is_queued(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    app.post("/forgot-password")
        .form([("email", user.email.as_str())])
        .await
        .assert_redirect();

    let emails = mail.queued::<ResetPasswordEmail>();
    assert_eq!(emails.len(), 1);
    assert!(!emails[0].mailable().token.is_empty());

    Ok(())
}

#[laravel::test]
async fn unknown_emails_get_the_same_status(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    app.post("/forgot-password")
        .form([("email", user.email.as_str())])
        .await
        .assert_redirect()
        .assert_session_has("status", SENT);

    app.post("/forgot-password")
        .form([("email", "nobody@example.com")])
        .await
        .assert_redirect()
        .assert_session_has("status", SENT);

    assert_eq!(mail.queued::<ResetPasswordEmail>().len(), 1);

    Ok(())
}

#[laravel::test]
async fn the_reset_page_renders_with_token_and_email(app: Application) {
    app.get("/reset-password/abc123?email=taylor%40example.com")
        .await
        .assert_inertia()
        .component("auth/reset-password")
        .equals("token", "abc123")
        .equals("email", "taylor@example.com")
        .equals("passwordRules", "minlength: 8;");
}

#[laravel::test]
async fn users_can_reset_their_password(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = create!(User::factory() { password: "old-password" }).await?;

    app.post("/forgot-password")
        .form([("email", user.email.as_str())])
        .await
        .assert_redirect();

    let token = mail.queued::<ResetPasswordEmail>()[0].mailable().token.clone();

    app.post("/reset-password")
        .form([
            ("token", token.as_str()),
            ("email", user.email.as_str()),
            ("password", "new-password-1"),
            ("password_confirmation", "new-password-1"),
        ])
        .await
        .assert_redirect_to("/login")
        .assert_session_has("status", "Your password has been reset.");

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "new-password-1")])
        .await
        .assert_redirect_to("/dashboard")
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn an_invalid_token_is_rejected(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/reset-password")
        .form([
            ("token", "not-a-real-token"),
            ("email", user.email.as_str()),
            ("password", "new-password-1"),
            ("password_confirmation", "new-password-1"),
        ])
        .await
        .assert_invalid(&["email"]);

    Ok(())
}
