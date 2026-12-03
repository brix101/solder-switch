use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_sign_up_page_renders(app: Application) {
    app.get("/sign-up").await.assert_ok();
}

#[laravel::test]
async fn new_users_can_sign_up(app: Application) {
    app.post("/sign-up")
        .form([
            ("name", "Ada Lovelace"),
            ("email", "Ada@Example.com"),
            ("password", "correct-horse"),
            ("password_confirmation", "correct-horse"),
        ])
        .await
        .assert_redirect_to("/dashboard")
        .assert_authenticated();
}

#[laravel::test]
async fn an_email_can_only_be_used_once(app: Application) -> laravel::Result<()> {
    create!(User::factory() { email: "taken@example.com" }).await?;

    app.post("/sign-up")
        .form([
            ("name", "Someone Else"),
            ("email", "TAKEN@example.com"),
            ("password", "correct-horse"),
            ("password_confirmation", "correct-horse"),
        ])
        .await
        .assert_invalid(&["email"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn the_passwords_must_match_and_be_long_enough(app: Application) {
    app.post("/sign-up")
        .form([
            ("name", "Ada Lovelace"),
            ("email", "ada@example.com"),
            ("password", "short"),
            ("password_confirmation", "different"),
        ])
        .await
        .assert_invalid(&["password"])
        .assert_guest();
}
