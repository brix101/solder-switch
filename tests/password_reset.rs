use app::models::{SocialAccount, User};
use laravel::auth::ResetPasswordEmail;
use laravel::auth::social::Provider;
use laravel::hash;
use laravel::mail::{self, MailFake};
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

const SENT: &str = "If that email has an account, we've sent it a link to reset the password.";

async fn request_link(app: &Application, email: &str) {
    app.post("/forgot-password")
        .from("/forgot-password")
        .form([("email", email)])
        .await
        .assert_redirect_to("/forgot-password")
        .assert_session_has("status", SENT);
}

fn token_from(mail: &MailFake) -> String {
    let emails = mail.queued::<ResetPasswordEmail>();
    assert_eq!(emails.len(), 1, "one reset email was queued");
    emails[0].mailable().token.clone()
}

async fn reset(app: &Application, email: &str, token: &str, password: &str) -> TestResponse {
    app.post("/reset-password")
        .from("/reset-password")
        .form([
            ("token", token),
            ("email", email),
            ("password", password),
            ("password_confirmation", password),
        ])
        .await
}

async fn password_is(user: &User, plain: &str) -> laravel::Result<bool> {
    Ok(match User::find(user.id).await?.expect("the user exists").password {
        Some(hash) => hash::check(plain, &hash).await,
        None => false,
    })
}

#[laravel::test]
async fn the_forgot_password_page_loads(app: Application) {
    app.get("/forgot-password")
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/ForgotPassword");
}

#[laravel::test]
async fn customers_get_a_reset_link_by_email(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = create!(User::factory() { email: "ada@example.com" }).await?;

    request_link(&app, "Ada@Example.com").await;

    mail.assert_queued_where::<ResetPasswordEmail>(|queued| queued.has_to(user.email.as_str()));

    Ok(())
}

#[laravel::test]
async fn unknown_emails_get_the_same_answer_and_no_email(app: Application) {
    let mail = mail::fake();

    request_link(&app, "nobody@example.com").await;

    mail.assert_nothing_sent();
}

#[laravel::test]
async fn the_link_opens_the_reset_form(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    create!(User::factory() { email: "ada@example.com" }).await?;
    request_link(&app, "ada@example.com").await;
    let token = token_from(&mail);

    app.get(format!("/reset-password/{token}?email=ada%40example.com"))
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/ResetPassword")
        .equals("token", token.as_str())
        .equals("email", "ada@example.com");

    Ok(())
}

#[laravel::test]
async fn a_bad_link_asks_for_a_new_one(app: Application) -> laravel::Result<()> {
    create!(User::factory() { email: "ada@example.com" }).await?;

    app.get("/reset-password/not-a-real-token?email=ada%40example.com")
        .await
        .assert_redirect_to("/forgot-password");

    Ok(())
}

#[laravel::test]
async fn customers_can_reset_their_password_once(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = create!(User::factory() { email: "ada@example.com", password: "old-password" }).await?;
    request_link(&app, "ada@example.com").await;
    let token = token_from(&mail);

    reset(&app, "ada@example.com", &token, "new-password-123")
        .await
        .assert_redirect_to("/login")
        .assert_session_has("status", "Your password was reset. You can log in with it now.");

    assert!(password_is(&user, "new-password-123").await?);
    assert!(!password_is(&user, "old-password").await?);

    reset(&app, "ada@example.com", &token, "another-password-456")
        .await
        .assert_redirect_back_with_errors(&["email"]);
    assert!(
        password_is(&user, "new-password-123").await?,
        "a used link doesn't work again"
    );

    Ok(())
}

#[laravel::test]
async fn a_token_only_works_for_its_own_email(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    create!(User::factory() { email: "ada@example.com" }).await?;
    let grace = create!(User::factory() { email: "grace@example.com", password: "grace-password" }).await?;
    request_link(&app, "ada@example.com").await;
    let token = token_from(&mail);

    reset(&app, "grace@example.com", &token, "new-password-123")
        .await
        .assert_redirect_back_with_errors(&["email"]);

    assert!(password_is(&grace, "grace-password").await?);

    Ok(())
}

#[laravel::test]
async fn google_only_customers_can_set_a_password_this_way(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = create!(User {
        name: "Ada",
        email: "ada@example.com",
        email_verified_at: laravel::now(),
    })
    .await?;
    create!(SocialAccount {
        user_id: user.id,
        provider: Provider::GOOGLE,
        provider_id: "google-123",
    })
    .await?;

    request_link(&app, "ada@example.com").await;
    let token = token_from(&mail);
    reset(&app, "ada@example.com", &token, "new-password-123")
        .await
        .assert_redirect_to("/login");

    assert!(password_is(&user, "new-password-123").await?);

    Ok(())
}
