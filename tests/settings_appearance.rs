use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_appearance_page_renders(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/settings/appearance")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("settings/appearance");

    Ok(())
}

#[laravel::test]
async fn a_dark_appearance_cookie_renders_the_dark_class(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/settings/appearance")
        .acting_as(&user)
        .header("cookie", "appearance=dark")
        .await
        .assert_see("class=\"dark\"");

    Ok(())
}

#[laravel::test]
async fn other_appearances_do_not_render_the_dark_class(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/settings/appearance")
        .acting_as(&user)
        .header("cookie", "appearance=light")
        .await
        .assert_dont_see("class=\"dark\"");

    Ok(())
}
