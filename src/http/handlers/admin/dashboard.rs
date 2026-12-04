use laravel::inertia::{self, Page, props};
use serde_json::json;

use crate::models::{Order, OrderStatus, Product};

pub async fn show() -> laravel::Result<Page> {
    let published = Product::published.eq(true);
    let sold = Order::status.is_in([OrderStatus::Paid, OrderStatus::Shipped, OrderStatus::Delivered]);

    let stats = json!({
        "products": Product::query().count().await?,
        "published": Product::query().filter(published.clone()).count().await?,
        "outOfStock": Product::query().filter(published & Product::stock.eq(0)).count().await?,
        "toShip": Order::query().filter(Order::status.eq(OrderStatus::Paid)).count().await?,
        "revenue": Order::query().filter(sold).sum(Order::total).await?.unwrap_or(0),
    });

    Ok(inertia::render("admin/Dashboard", props! { stats }))
}
