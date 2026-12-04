use app::models::{Order, OrderItem, OrderStatus, Product, User};
use laravel::model::create;
use laravel::testing::prelude::*;

/// An order for two of `product`, whose stock already went down at checkout.
async fn order_for(product: &Product, status: OrderStatus) -> laravel::Result<Order> {
    let order = Order::factory().status(status).create().await?;
    create!(OrderItem {
        order_id: order.id,
        product_id: product.id,
        name: product.name.clone(),
        price: product.price,
        quantity: 2,
    })
    .await?;
    Ok(order)
}

async fn reload(order: &Order) -> laravel::Result<Order> {
    Ok(Order::find(order.id).await?.expect("the order exists"))
}

fn url(order: &Order) -> String {
    format!("/admin/orders/{}", order.id)
}

#[laravel::test]
async fn regular_users_cannot_manage_orders(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let order = Order::factory().status(OrderStatus::Paid).create().await?;

    app.get("/admin/orders").acting_as(&user).await.assert_forbidden();
    app.get(url(&order)).acting_as(&user).await.assert_forbidden();
    app.put(url(&order))
        .acting_as(&user)
        .form([("status", "cancelled")])
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn admins_can_filter_orders_by_status(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    Order::factory().status(OrderStatus::Paid).count(2).create().await?;
    Order::factory().status(OrderStatus::Shipped).create().await?;

    app.get("/admin/orders")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("admin/orders/Index")
        .has_count("orders", 3)
        .equals("counts.paid", 2)
        .equals("counts.shipped", 1);

    app.get("/admin/orders?status=paid")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("orders", 2)
        .equals("status", "paid");

    Ok(())
}

#[laravel::test]
async fn shipping_needs_a_tracking_number(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let order = Order::factory().status(OrderStatus::Paid).create().await?;

    app.put(url(&order))
        .acting_as(&admin)
        .from(&url(&order))
        .form([("status", "shipped")])
        .await
        .assert_redirect_back_with_errors(&["tracking_number"]);

    assert_eq!(reload(&order).await?.status, OrderStatus::Paid);

    Ok(())
}

#[laravel::test]
async fn shipping_records_the_tracking_number(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let order = Order::factory().status(OrderStatus::Paid).create().await?;

    app.put(url(&order))
        .acting_as(&admin)
        .from(&url(&order))
        .form([("status", "shipped"), ("tracking_number", "1Z999AA10123456784")])
        .await
        .assert_redirect_back_without_errors();

    let order = reload(&order).await?;
    assert_eq!(order.status, OrderStatus::Shipped);
    assert_eq!(order.tracking_number.as_deref(), Some("1Z999AA10123456784"));
    assert!(order.shipped_at.is_some());

    Ok(())
}

#[laravel::test]
async fn a_delivered_order_cannot_be_shipped_again(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let order = Order::factory().status(OrderStatus::Delivered).create().await?;

    app.put(url(&order))
        .acting_as(&admin)
        .from(&url(&order))
        .form([("status", "shipped"), ("tracking_number", "1Z999")])
        .await
        .assert_redirect_back();

    let order = reload(&order).await?;
    assert_eq!(order.status, OrderStatus::Delivered);
    assert_eq!(order.tracking_number, None);

    Ok(())
}

#[laravel::test]
async fn cancelling_puts_the_stock_back_once(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let product = create!(Product::factory().published() { stock: 3 }).await?;
    let order = order_for(&product, OrderStatus::Paid).await?;

    for _ in 0..2 {
        app.put(url(&order))
            .acting_as(&admin)
            .from(&url(&order))
            .form([("status", "cancelled")])
            .await
            .assert_redirect_back();
    }

    assert_eq!(reload(&order).await?.status, OrderStatus::Cancelled);
    assert_eq!(Product::find(product.id).await?.expect("the product exists").stock, 5);

    Ok(())
}

#[laravel::test]
async fn the_dashboard_counts_orders_to_ship_and_revenue(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    create!(Order::factory().status(OrderStatus::Paid) { total: 10_000 }).await?;
    create!(Order::factory().status(OrderStatus::Delivered) { total: 5_000 }).await?;
    create!(Order::factory().status(OrderStatus::Pending) { total: 99_999 }).await?;
    create!(Order::factory().status(OrderStatus::Cancelled) { total: 99_999 }).await?;

    app.get("/admin")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("stats.toShip", 1)
        .equals("stats.revenue", 15_000);

    Ok(())
}
