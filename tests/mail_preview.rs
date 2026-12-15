use laravel::testing::prelude::*;

// Without `app::testing::configure`, whose `refresh_database` refuses to run outside `testing`.
fn local_app() -> Application {
    app::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", "local"),
            ("MAIL_MAILER", "log"),
            ("SESSION_DRIVER", "memory"),
        ])
        .create()
}

#[laravel::test(app = local_app)]
async fn the_index_lists_the_mails(app: Application) {
    app.get("/mail-preview")
        .await
        .assert_ok()
        .assert_see("reset-password")
        .assert_see("verify-email");
}

#[laravel::test(app = local_app)]
async fn each_mail_renders(app: Application) {
    app.get("/mail-preview/reset-password")
        .await
        .assert_ok()
        .assert_see("Reset your password");
    app.get("/mail-preview/verify-email")
        .await
        .assert_ok()
        .assert_see("Verify");
}

#[laravel::test(app = local_app)]
async fn unknown_mails_are_not_found(app: Application) {
    app.get("/mail-preview/nope").await.assert_not_found();
}

#[laravel::test]
async fn the_preview_is_only_available_locally(app: Application) {
    app.get("/mail-preview").await.assert_not_found();
}
