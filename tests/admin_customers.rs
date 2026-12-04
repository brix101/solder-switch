use app::models::{Order, OrderStatus, Product, Review, SocialAccount, User};
use laravel::auth::social::Provider;
use laravel::model::create;
use laravel::testing::prelude::*;

async fn order(user: &User, status: OrderStatus, total: i64) -> laravel::Result<Order> {
    create!(Order::factory().status(status) { user_id: user.id, total: total }).await
}

async fn reload(user: &User) -> laravel::Result<User> {
    Ok(User::find(user.id).await?.expect("the user exists"))
}

fn admin_url(user: &User) -> String {
    format!("/admin/customers/{}/admin", user.id)
}

#[laravel::test]
async fn admins_see_every_customer_with_what_they_spent(app: Application) -> laravel::Result<()> {
    let admin = create!(User::factory().admin() { name: "Admin" }).await?;
    let ada = create!(User::factory() { name: "Ada Lovelace" }).await?;
    order(&ada, OrderStatus::Paid, 10_000).await?;
    order(&ada, OrderStatus::Delivered, 5_000).await?;
    // Never paid for: not counted.
    order(&ada, OrderStatus::Pending, 99_000).await?;
    order(&ada, OrderStatus::Cancelled, 99_000).await?;
    create!(SocialAccount {
        user_id: ada.id,
        provider: Provider::GOOGLE,
        provider_id: "google-1"
    })
    .await?;
    create!(User::factory().unverified() { name: "Grace" }).await?;

    app.get("/admin/customers")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("admin/customers/Index")
        .has_count("customers", 3)
        .satisfies("customers", |customers: Vec<serde_json::Value>| {
            let ada = customers
                .iter()
                .find(|customer| customer["name"] == "Ada Lovelace")
                .expect("Ada is listed");
            let grace = customers
                .iter()
                .find(|customer| customer["name"] == "Grace")
                .expect("Grace is listed");
            ada["orders"] == 2
                && ada["spent"] == 15_000
                && ada["google"] == true
                && ada["verified"] == true
                && grace["orders"] == 0
                && grace["spent"] == 0
                && grace["verified"] == false
        });

    Ok(())
}

#[laravel::test]
async fn admins_can_search_by_name_or_email(app: Application) -> laravel::Result<()> {
    let admin = create!(User::factory().admin() { name: "Admin", email: "admin@example.com" }).await?;
    create!(User::factory() { name: "Ada Lovelace", email: "ada@example.com" }).await?;
    create!(User::factory() { name: "Grace Hopper", email: "grace@navy.example" }).await?;

    app.get("/admin/customers?q=lovelace")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("customers", 1)
        .equals("customers.0.name", "Ada Lovelace")
        .equals("q", "lovelace");

    app.get("/admin/customers?q=NAVY")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("customers", 1)
        .equals("customers.0.name", "Grace Hopper");

    // `%` is a plain character, not a wildcard.
    app.get("/admin/customers?q=%25")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("customers", 0);

    Ok(())
}

#[laravel::test]
async fn the_customer_page_shows_orders_and_reviews(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let ada = User::factory().create().await?;
    let older = order(&ada, OrderStatus::Shipped, 20_000).await?;
    let newer = order(&ada, OrderStatus::Pending, 7_000).await?;
    order(&admin, OrderStatus::Paid, 1_000).await?;
    let product = create!(Product::factory().published() { name: "Split 42" }).await?;
    create!(Review::factory() { product_id: product.id, user_id: ada.id, rating: 5 }).await?;

    app.get(format!("/admin/customers/{}", ada.id))
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("admin/customers/Show")
        .equals("customer.id", ada.id)
        .missing("customer.password")
        .has_count("orders", 2)
        .equals("orders.0.id", newer.id)
        .equals("orders.1.id", older.id)
        .equals("spending.orders", 1)
        .equals("spending.spent", 20_000)
        .has_count("reviews", 1)
        .equals("reviews.0.product_name", "Split 42")
        .equals("reviews.0.rating", 5)
        .equals("hasPassword", true)
        .equals("isMe", false);

    Ok(())
}

#[laravel::test]
async fn admins_can_make_and_remove_other_admins(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let ada = User::factory().create().await?;

    app.put(admin_url(&ada))
        .acting_as(&admin)
        .from(&format!("/admin/customers/{}", ada.id))
        .form([("is_admin", "1")])
        .await
        .assert_redirect_back();
    assert!(reload(&ada).await?.is_admin);

    // Leaving the field out means "not an admin".
    app.put(admin_url(&ada))
        .acting_as(&admin)
        .from(&format!("/admin/customers/{}", ada.id))
        .await
        .assert_redirect_back();
    assert!(!reload(&ada).await?.is_admin);

    Ok(())
}

#[laravel::test]
async fn admins_cannot_remove_their_own_access(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let page = format!("/admin/customers/{}", admin.id);

    let response = app
        .put(admin_url(&admin))
        .acting_as(&admin)
        .from(&page)
        .form([("is_admin", "0")])
        .await;
    response.assert_redirect_back();
    assert!(reload(&admin).await?.is_admin);

    app.get(&page)
        .acting_as(&admin)
        .with_cookies_from(&response)
        .await
        .assert_inertia()
        .flash("error", "You can't remove your own admin access.")
        .equals("isMe", true);

    Ok(())
}

#[laravel::test]
async fn regular_users_cannot_see_or_change_customers(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;

    app.get("/admin/customers").acting_as(&user).await.assert_forbidden();
    app.get(format!("/admin/customers/{}", other.id))
        .acting_as(&user)
        .await
        .assert_forbidden();
    app.put(admin_url(&user))
        .acting_as(&user)
        .form([("is_admin", "1")])
        .await
        .assert_forbidden();

    assert!(!reload(&user).await?.is_admin);

    Ok(())
}

#[laravel::test]
async fn an_unknown_customer_is_not_found(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.get("/admin/customers/999999")
        .acting_as(&admin)
        .await
        .assert_not_found();

    Ok(())
}
