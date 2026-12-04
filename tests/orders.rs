use app::models::{Order, OrderItem, OrderStatus, User};
use laravel::model::create;
use laravel::testing::prelude::*;

async fn order_with_item(user: &User, status: OrderStatus) -> laravel::Result<Order> {
    let order = create!(Order::factory().status(status) { user_id: user.id }).await?;
    create!(OrderItem {
        order_id: order.id,
        name: "Split 42",
        price: 18_900,
        quantity: 1,
    })
    .await?;
    Ok(order)
}

#[laravel::test]
async fn guests_are_sent_to_log_in(app: Application) {
    app.get("/orders").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn customers_see_only_their_own_paid_orders(app: Application) -> laravel::Result<()> {
    let ada = User::factory().create().await?;
    let grace = User::factory().create().await?;
    let paid = order_with_item(&ada, OrderStatus::Paid).await?;
    let shipped = order_with_item(&ada, OrderStatus::Shipped).await?;
    order_with_item(&ada, OrderStatus::Pending).await?;
    order_with_item(&grace, OrderStatus::Paid).await?;

    app.get("/orders")
        .acting_as(&ada)
        .await
        .assert_ok()
        .assert_inertia()
        .component("orders/Index")
        .has_count("orders", 2)
        .equals("orders.0.id", shipped.id)
        .equals("orders.1.id", paid.id);

    Ok(())
}

#[laravel::test]
async fn a_customer_can_open_their_order(app: Application) -> laravel::Result<()> {
    let ada = User::factory().create().await?;
    let order = order_with_item(&ada, OrderStatus::Paid).await?;

    app.get(format!("/orders/{}", order.id))
        .acting_as(&ada)
        .await
        .assert_ok()
        .assert_inertia()
        .component("orders/Show")
        .equals("order.status", "paid")
        .has_count("items", 1)
        .equals("items.0.name", "Split 42");

    Ok(())
}

#[laravel::test]
async fn someone_elses_order_is_not_found(app: Application) -> laravel::Result<()> {
    let ada = User::factory().create().await?;
    let grace = User::factory().create().await?;
    let order = order_with_item(&grace, OrderStatus::Paid).await?;

    app.get(format!("/orders/{}", order.id))
        .acting_as(&ada)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn an_unpaid_checkout_is_not_an_order_yet(app: Application) -> laravel::Result<()> {
    let ada = User::factory().create().await?;
    let order = order_with_item(&ada, OrderStatus::Pending).await?;

    app.get(format!("/orders/{}", order.id))
        .acting_as(&ada)
        .await
        .assert_not_found();

    Ok(())
}
