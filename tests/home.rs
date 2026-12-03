use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_home_page_renders_for_guests(app: Application) {
    app.get("/").await.assert_ok();
}

#[laravel::test]
async fn the_home_page_renders_for_logged_in_users(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/").acting_as(&user).await.assert_ok();

    Ok(())
}
