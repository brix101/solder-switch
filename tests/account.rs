use app::models::{Order, OrderStatus, User};
use laravel::hash;
use laravel::model::create;
use laravel::testing::prelude::*;

async fn reload(user: &User) -> laravel::Result<User> {
    Ok(User::find(user.id).await?.expect("the user exists"))
}

async fn password_is(user: &User, plain: &str) -> laravel::Result<bool> {
    Ok(match reload(user).await?.password {
        Some(hash) => hash::check(plain, &hash).await,
        None => false,
    })
}

#[laravel::test]
async fn guests_are_sent_to_log_in(app: Application) {
    app.get("/account").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn the_dashboard_shows_the_customers_orders(app: Application) -> laravel::Result<()> {
    let ada = User::factory().create().await?;
    let grace = User::factory().create().await?;
    for status in [
        OrderStatus::Paid,
        OrderStatus::Shipped,
        OrderStatus::Delivered,
        OrderStatus::Delivered,
        OrderStatus::Pending,
    ] {
        create!(Order::factory().status(status) { user_id: ada.id }).await?;
    }
    create!(Order::factory().status(OrderStatus::Paid) { user_id: grace.id }).await?;

    app.get("/dashboard")
        .acting_as(&ada)
        .await
        .assert_ok()
        .assert_inertia()
        .component("account/Dashboard")
        .equals("orderCount", 4)
        .equals("toArrive", 2)
        .has_count("recentOrders", 3)
        .equals("user.name", ada.name.as_str())
        .equals("user.isAdmin", false);

    Ok(())
}

#[laravel::test]
async fn customers_can_update_their_profile(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put("/account/profile")
        .acting_as(&user)
        .from("/account")
        .form([("name", "Ada Lovelace"), ("email", "Ada@Example.com")])
        .await
        .assert_redirect_back_without_errors();

    let user = reload(&user).await?;
    assert_eq!(user.name, "Ada Lovelace");
    assert_eq!(user.email, "ada@example.com");
    assert_eq!(user.email_verified_at, None, "a new email isn't verified yet");

    Ok(())
}

#[laravel::test]
async fn keeping_the_same_email_keeps_it_verified(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put("/account/profile")
        .acting_as(&user)
        .from("/account")
        .form([("name", "New Name"), ("email", user.email.as_str())])
        .await
        .assert_redirect_back_without_errors();

    assert!(reload(&user).await?.email_verified_at.is_some());

    Ok(())
}

#[laravel::test]
async fn the_email_cannot_belong_to_someone_else(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;

    app.put("/account/profile")
        .acting_as(&user)
        .from("/account")
        .form([("name", "Ada"), ("email", other.email.as_str())])
        .await
        .assert_redirect_back_with_errors(&["email"]);

    Ok(())
}

#[laravel::test]
async fn changing_the_password_needs_the_current_one(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "old-password" }).await?;

    app.put("/account/password")
        .acting_as(&user)
        .from("/account")
        .form([
            ("current_password", "wrong-password"),
            ("password", "new-password-123"),
            ("password_confirmation", "new-password-123"),
        ])
        .await
        .assert_redirect_back_with_errors(&["current_password"]);

    assert!(password_is(&user, "old-password").await?);

    Ok(())
}

#[laravel::test]
async fn customers_can_change_their_password(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "old-password" }).await?;

    app.put("/account/password")
        .acting_as(&user)
        .from("/account")
        .form([
            ("current_password", "old-password"),
            ("password", "new-password-123"),
            ("password_confirmation", "new-password-123"),
        ])
        .await
        .assert_redirect_back_without_errors();

    assert!(password_is(&user, "new-password-123").await?);

    Ok(())
}
