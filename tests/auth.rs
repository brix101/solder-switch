use app::models::User;
use laravel::model::create;
use laravel::rate_limit::TooManyAttempts;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_login_page_renders(app: Application) {
    app.get("/login").await.assert_ok();
}

#[laravel::test]
async fn guests_are_redirected_to_login(app: Application) {
    app.get("/dashboard").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn logged_in_users_skip_the_login_page(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/login")
        .acting_as(&user)
        .await
        .assert_redirect_to("/dashboard");

    Ok(())
}

#[laravel::test]
async fn users_can_log_in_and_see_the_dashboard(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    let response = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;

    response.assert_redirect_to("/dashboard").assert_authenticated_as(&user);

    app.get("/dashboard")
        .with_cookies_from(&response)
        .await
        .assert_ok()
        .assert_see(&user.name);

    Ok(())
}

#[laravel::test]
async fn the_email_is_not_case_sensitive(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() {
        email: "ada@example.com",
        password: "password",
    })
    .await?;

    app.post("/login")
        .form([("email", "ADA@Example.com"), ("password", "password")])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn a_wrong_password_is_rejected(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "wrong-password")])
        .await
        .assert_invalid(&["email"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn the_password_is_required(app: Application) {
    app.post("/login")
        .form([("email", "ada@example.com"), ("password", "")])
        .await
        .assert_invalid(&["password"]);
}

#[laravel::test]
async fn remember_me_stores_a_remember_token(app: Application) -> laravel::Result<()> {
    let mut user = create!(User::factory() { password: "password" }).await?;
    let email = user.email.clone();

    app.post("/login")
        .form([("email", email.as_str()), ("password", "password")])
        .await
        .assert_authenticated_as(&user);
    user.refresh().await?;
    assert!(user.remember_token.is_none(), "no token without the checkbox");

    app.post("/login")
        .form([("email", email.as_str()), ("password", "password"), ("remember", "on")])
        .await
        .assert_authenticated_as(&user);
    user.refresh().await?;
    assert!(user.remember_token.is_some(), "a token when the box is ticked");

    Ok(())
}

#[laravel::test]
async fn users_can_log_out(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/logout")
        .acting_as(&user)
        .await
        .assert_redirect_to("/")
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn failed_logins_are_limited_to_five_a_minute(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;
    let wrong = [("email", user.email.as_str()), ("password", "wrong-password")];
    let right = [("email", user.email.as_str()), ("password", "password")];

    for _ in 0..5 {
        app.post("/login").form(wrong).await.assert_invalid(&["email"]);
    }

    // Even the right password is blocked once the limit is reached...
    app.post("/login")
        .form(right)
        .await
        .assert_status(429)
        .assert_error::<TooManyAttempts>()
        .assert_guest();

    // ...until the minute is up.
    app.travel(2.minutes());

    app.post("/login").form(right).await.assert_authenticated_as(&user);

    Ok(())
}
