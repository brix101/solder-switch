use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_are_sent_to_login(app: Application) {
    app.get("/admin").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn regular_users_are_forbidden(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/admin").acting_as(&user).await.assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn admins_can_see_the_admin_page(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.get("/admin").acting_as(&admin).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn new_sign_ups_are_not_admins(app: Application) {
    let response = app
        .post("/sign-up")
        .form([
            ("name", "New Customer"),
            ("email", "customer@example.com"),
            ("password", "correct-horse"),
            ("password_confirmation", "correct-horse"),
        ])
        .await;

    response.assert_authenticated();

    app.get("/admin").with_cookies_from(&response).await.assert_forbidden();
}
