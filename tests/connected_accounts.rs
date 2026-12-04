use app::models::{SocialAccount, User};
use laravel::auth::social::{self, Provider};
use laravel::hash;
use laravel::model::create;
use laravel::testing::prelude::*;

async fn google_ids(user: &User) -> laravel::Result<Vec<String>> {
    Ok(SocialAccount::query()
        .filter(SocialAccount::user_id.eq(user.id))
        .get()
        .await?
        .into_iter()
        .map(|account| account.provider_id)
        .collect())
}

async fn link_google(user: &User, google_id: &str) -> laravel::Result<SocialAccount> {
    create!(SocialAccount {
        user_id: user.id,
        provider: Provider::GOOGLE,
        provider_id: google_id,
    })
    .await
}

/// Signed up with Google, never set a password.
async fn google_only_user() -> laravel::Result<User> {
    let user = create!(User {
        name: "Ada",
        email: "ada@example.com",
        email_verified_at: laravel::now(),
    })
    .await?;
    link_google(&user, "google-123").await?;
    Ok(user)
}

#[laravel::test]
async fn settings_shows_how_the_customer_logs_in(app: Application) -> laravel::Result<()> {
    let user = google_only_user().await?;

    app.get("/account")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("account/Settings")
        .equals("hasPassword", false)
        .equals("connections.0.provider", "google")
        .equals("connections.0.connected", true);

    let other = User::factory().create().await?;
    app.get("/account")
        .acting_as(&other)
        .await
        .assert_inertia()
        .equals("hasPassword", true)
        .equals("connections.0.connected", false);

    Ok(())
}

#[laravel::test]
async fn logged_in_customers_can_connect_google(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    // The address at Google doesn't need to match: the session already proves who this is.
    let _social = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("google-123").unverified_email("someone-else@example.com"),
    );

    let response = app.get("/auth/google/callback").acting_as(&user).await;
    response.assert_redirect_to("/account");

    assert_eq!(google_ids(&user).await?, ["google-123"]);
    app.get("/account")
        .acting_as(&user)
        .with_cookies_from(&response)
        .await
        .assert_inertia()
        .flash("success", "Google is connected. You can now log in with it.");

    Ok(())
}

#[laravel::test]
async fn a_google_account_linked_to_someone_else_is_refused(app: Application) -> laravel::Result<()> {
    let owner = google_only_user().await?;
    let user = User::factory().create().await?;
    let _social = social::fake().with(Provider::GOOGLE, social::User::fake("google-123"));

    app.get("/auth/google/callback")
        .acting_as(&user)
        .await
        .assert_redirect_to("/account");

    assert!(google_ids(&user).await?.is_empty());
    assert_eq!(google_ids(&owner).await?, ["google-123"]);

    Ok(())
}

#[laravel::test]
async fn a_second_google_account_is_refused(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    link_google(&user, "google-123").await?;
    let _social = social::fake().with(Provider::GOOGLE, social::User::fake("google-456"));

    app.get("/auth/google/callback")
        .acting_as(&user)
        .await
        .assert_redirect_to("/account");

    assert_eq!(google_ids(&user).await?, ["google-123"]);

    Ok(())
}

#[laravel::test]
async fn cancelling_a_connection_returns_to_settings(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let _social = social::fake().denied(Provider::GOOGLE);

    app.get("/auth/google/callback")
        .acting_as(&user)
        .await
        .assert_redirect_to("/account");

    Ok(())
}

#[laravel::test]
async fn customers_with_a_password_can_disconnect_google(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    link_google(&user, "google-123").await?;

    app.delete("/account/connections/google")
        .acting_as(&user)
        .from("/account")
        .await
        .assert_redirect_to("/account");

    assert!(google_ids(&user).await?.is_empty());

    Ok(())
}

#[laravel::test]
async fn the_last_way_in_cannot_be_disconnected(app: Application) -> laravel::Result<()> {
    let user = google_only_user().await?;

    app.delete("/account/connections/google")
        .acting_as(&user)
        .from("/account")
        .await
        .assert_redirect_to("/account");

    assert_eq!(google_ids(&user).await?, ["google-123"]);

    Ok(())
}

#[laravel::test]
async fn google_only_customers_can_set_a_password(app: Application) -> laravel::Result<()> {
    let user = google_only_user().await?;

    app.put("/account/password")
        .acting_as(&user)
        .from("/account")
        .form([
            ("password", "new-password-123"),
            ("password_confirmation", "new-password-123"),
        ])
        .await
        .assert_redirect_back_without_errors();

    let hash = User::find(user.id)
        .await?
        .expect("the user exists")
        .password
        .expect("a password was set");
    assert!(hash::check("new-password-123", &hash).await);

    app.post("/login")
        .form([("email", "ada@example.com"), ("password", "new-password-123")])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn customers_with_a_password_still_need_the_current_one(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put("/account/password")
        .acting_as(&user)
        .from("/account")
        .form([
            ("password", "new-password-123"),
            ("password_confirmation", "new-password-123"),
        ])
        .await
        .assert_redirect_back_with_errors(&["current_password"]);

    Ok(())
}
