use app::models::{Order, OrderStatus, User};
use app::stripe;
use laravel::auth::VerificationEmail;
use laravel::auth::social::{self, Provider};
use laravel::mail::{self, MailFake};
use laravel::model::create;
use laravel::testing::prelude::*;

fn link_from(mail: &MailFake) -> String {
    let emails = mail.queued::<VerificationEmail>();
    assert_eq!(emails.len(), 1, "one verification email was queued");
    emails[0].mailable().url.clone()
}

async fn reload(user: &User) -> laravel::Result<User> {
    Ok(User::find(user.id).await?.expect("the user exists"))
}

async fn owner_of(order: &Order) -> laravel::Result<Option<u64>> {
    Ok(Order::find(order.id).await?.expect("the order exists").user_id)
}

async fn guest_order(email: &str) -> laravel::Result<Order> {
    create!(Order::factory().status(OrderStatus::Paid) { email: email }).await
}

#[laravel::test]
async fn signing_up_sends_a_verification_link(app: Application) {
    let mail = mail::fake();

    app.post("/sign-up")
        .form([
            ("name", "Ada"),
            ("email", "ada@example.com"),
            ("password", "password-123"),
            ("password_confirmation", "password-123"),
        ])
        .await
        .assert_redirect_to("/dashboard");

    mail.assert_queued_where::<VerificationEmail>(|queued| queued.has_to("ada@example.com"));
}

#[laravel::test]
async fn changing_the_email_sends_a_link_to_the_new_address(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    app.put("/account/profile")
        .acting_as(&user)
        .from("/account")
        .form([("name", "Ada"), ("email", "new@example.com")])
        .await
        .assert_redirect_back_without_errors();

    mail.assert_queued_where::<VerificationEmail>(|queued| queued.has_to("new@example.com"));

    Ok(())
}

#[laravel::test]
async fn account_pages_know_the_email_is_unverified(app: Application) -> laravel::Result<()> {
    let user = User::factory().unverified().create().await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("user.emailVerified", false);

    Ok(())
}

#[laravel::test]
async fn verifying_brings_in_guest_orders_with_that_email(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = create!(User::factory().unverified() { email: "ada@example.com" }).await?;
    let hers = guest_order("ada@example.com").await?;
    let someone_elses = guest_order("grace@example.com").await?;

    app.post("/verify-email").acting_as(&user).await.assert_redirect();
    let link = link_from(&mail);

    app.get(&link).acting_as(&user).await.assert_redirect_to("/dashboard");

    assert!(reload(&user).await?.email_verified_at.is_some());
    assert_eq!(owner_of(&hers).await?, Some(user.id));
    assert_eq!(owner_of(&someone_elses).await?, None);

    Ok(())
}

#[laravel::test]
async fn unverified_accounts_get_no_guest_orders(app: Application) -> laravel::Result<()> {
    // Anyone can sign up with Ada's address; that alone mustn't show them her orders.
    let user = create!(User::factory().unverified() { email: "ada@example.com" }).await?;
    let order = guest_order("ada@example.com").await?;

    app.get("/orders")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("orders", 0);
    assert_eq!(owner_of(&order).await?, None);

    Ok(())
}

#[laravel::test]
async fn a_bad_link_asks_for_a_new_one(app: Application) -> laravel::Result<()> {
    let user = User::factory().unverified().create().await?;

    app.get(format!("/verify-email/{}/not-the-right-hash", user.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/verify-email");

    assert!(reload(&user).await?.email_verified_at.is_none());

    Ok(())
}

#[laravel::test]
async fn verified_customers_are_not_sent_another_link(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    app.post("/verify-email")
        .acting_as(&user)
        .await
        .assert_redirect_to("/dashboard");

    mail.assert_nothing_sent();

    Ok(())
}

#[laravel::test]
async fn google_login_brings_in_guest_orders(app: Application) -> laravel::Result<()> {
    let order = guest_order("ada@example.com").await?;
    let _social = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("google-123").verified_email("ada@example.com"),
    );

    app.get("/auth/google/callback").await.assert_redirect_to("/dashboard");

    let user = User::first_where(User::email.eq("ada@example.com"))
        .await?
        .expect("the account was created");
    assert_eq!(owner_of(&order).await?, Some(user.id));

    Ok(())
}

#[laravel::test]
async fn a_paid_guest_order_goes_to_the_verified_account_with_its_email(app: Application) -> laravel::Result<()> {
    let verified = create!(User::factory() { email: "ada@example.com" }).await?;
    create!(User::factory().unverified() { email: "grace@example.com" }).await?;
    let ada_order = create!(Order::factory() { stripe_session_id: "cs_test_ada" }).await?;
    let grace_order = create!(Order::factory() { stripe_session_id: "cs_test_grace" }).await?;

    for (session_id, email) in [
        ("cs_test_ada", "Ada@Example.com"),
        ("cs_test_grace", "grace@example.com"),
    ] {
        let payload = json!({
            "type": "checkout.session.completed",
            "data": { "object": {
                "id": session_id,
                "payment_status": "paid",
                "customer_details": { "email": email },
            } },
        })
        .to_string();
        app.post("/stripe/webhook")
            .header("content-type", "application/json")
            .header("stripe-signature", stripe::sign(payload.as_bytes(), "whsec_test"))
            .body(payload)
            .await
            .assert_ok();
    }

    assert_eq!(owner_of(&ada_order).await?, Some(verified.id));
    assert_eq!(owner_of(&grace_order).await?, None, "Grace's account isn't verified");

    Ok(())
}
