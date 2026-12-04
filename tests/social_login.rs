use app::models::{SocialAccount, User};
use laravel::auth::social::{self, Provider};
use laravel::model::create;
use laravel::testing::prelude::*;

async fn user_with_email(email: &str) -> laravel::Result<Option<User>> {
    User::first_where(User::email.eq(email)).await
}

async fn linked_accounts(user: &User) -> laravel::Result<u64> {
    SocialAccount::query()
        .filter(SocialAccount::user_id.eq(user.id))
        .count()
        .await
}

#[laravel::test]
async fn the_button_sends_people_to_google(app: Application) {
    let social = social::fake();

    app.get("/auth/google/redirect").await.assert_redirect();

    social.assert_redirected(Provider::GOOGLE);
}

#[laravel::test]
async fn new_people_can_sign_up_with_google(app: Application) -> laravel::Result<()> {
    let _social = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("google-123")
            .name("Ada Lovelace")
            .verified_email("Ada@Example.com"),
    );

    let response = app.get("/auth/google/callback").await;
    response.assert_redirect_to("/dashboard");
    app.get("/dashboard").with_cookies_from(&response).await.assert_ok();

    let user = user_with_email("ada@example.com")
        .await?
        .expect("the account was created");
    assert_eq!(user.name, "Ada Lovelace");
    assert!(user.email_verified_at.is_some());
    assert!(user.password.is_none());
    assert_eq!(linked_accounts(&user).await?, 1);

    Ok(())
}

#[laravel::test]
async fn returning_people_are_found_by_their_google_id(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    create!(SocialAccount {
        user_id: user.id,
        provider: Provider::GOOGLE,
        provider_id: "google-123",
    })
    .await?;
    // They changed their address at Google since they last signed in.
    let _social = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("google-123").verified_email("new-address@example.com"),
    );

    app.get("/auth/google/callback")
        .await
        .assert_redirect_to("/dashboard")
        .assert_authenticated_as(&user);

    assert_eq!(User::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn google_links_to_a_verified_account_with_the_same_email(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { email: "ada@example.com", password: "password" }).await?;
    let _social = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("google-123").verified_email("ada@example.com"),
    );

    app.get("/auth/google/callback").await.assert_authenticated_as(&user);

    assert_eq!(linked_accounts(&user).await?, 1);
    assert!(
        User::find(user.id).await?.expect("the user exists").password.is_some(),
        "a verified account keeps its password"
    );

    Ok(())
}

#[laravel::test]
async fn linking_an_unverified_account_removes_its_password(app: Application) -> laravel::Result<()> {
    // Someone signed up with Ada's address and a password of their choosing.
    let squatter =
        create!(User::factory().unverified() { email: "ada@example.com", password: "chosen-by-someone-else" }).await?;
    let _social = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("google-123").verified_email("ada@example.com"),
    );

    app.get("/auth/google/callback")
        .await
        .assert_authenticated_as(&squatter);

    let user = User::find(squatter.id).await?.expect("the user exists");
    assert!(user.password.is_none(), "the unverified password no longer works");
    assert!(user.email_verified_at.is_some());

    app.post("/login")
        .form([("email", "ada@example.com"), ("password", "chosen-by-someone-else")])
        .await
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn an_unverified_google_email_is_not_trusted(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { email: "ada@example.com" }).await?;
    let _social = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("google-123").unverified_email("ada@example.com"),
    );

    app.get("/auth/google/callback")
        .await
        .assert_redirect_to("/login")
        .assert_guest();

    assert_eq!(linked_accounts(&user).await?, 0);
    assert_eq!(User::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn cancelling_at_google_returns_to_the_login_page(app: Application) {
    let _social = social::fake().denied(Provider::GOOGLE);

    app.get("/auth/google/callback")
        .await
        .assert_redirect_to("/login")
        .assert_session_has("status", "Google sign-in was cancelled.");
}

#[laravel::test]
async fn google_only_accounts_cannot_log_in_with_a_password(app: Application) -> laravel::Result<()> {
    create!(User {
        name: "Ada",
        email: "ada@example.com",
        email_verified_at: laravel::now(),
    })
    .await?;

    app.post("/login")
        .form([("email", "ada@example.com"), ("password", "anything")])
        .await
        .assert_guest();

    Ok(())
}
