use app::models::User;
use laravel::auth::VerificationEmail;
use laravel::mail;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_registration_page_renders(app: Application) {
    app.get("/register")
        .await
        .assert_inertia()
        .component("auth/register")
        .equals("passwordRules", "minlength: 8;");
}

#[laravel::test]
async fn new_users_can_register(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();

    app.post("/register")
        .form([
            ("name", "Taylor Otwell"),
            ("email", "taylor@example.com"),
            ("password", "secret-password-1"),
            ("password_confirmation", "secret-password-1"),
        ])
        .await
        .assert_redirect_to("/dashboard");

    let user = User::first_where(User::email.eq("taylor@example.com"))
        .await?
        .expect("the user was created");

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_redirect_to("/verify-email");
    assert_eq!(mail.queued::<VerificationEmail>().len(), 1);

    Ok(())
}

#[laravel::test]
async fn registration_rejects_a_taken_email_in_any_case(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let email = user.email.to_uppercase();

    app.post("/register")
        .form([
            ("name", "Taylor Otwell"),
            ("email", email.as_str()),
            ("password", "secret-password-1"),
            ("password_confirmation", "secret-password-1"),
        ])
        .await
        .assert_invalid(&["email"])
        .assert_guest();

    app.assert_database_count("users", 1).await;

    Ok(())
}

#[laravel::test]
async fn registration_requires_a_confirmed_password(app: Application) {
    app.post("/register")
        .form([
            ("name", "Taylor Otwell"),
            ("email", "taylor@example.com"),
            ("password", "secret-password-1"),
            ("password_confirmation", "different-password"),
        ])
        .await
        .assert_invalid(&["password"])
        .assert_guest();
}
