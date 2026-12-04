use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};

use crate::models::{Order, OrderStatus, User};

#[laravel::auth::page(home)]
pub async fn show(user: Authenticated<User>) -> laravel::Result<Page> {
    let orders = Order::query()
        .filter(Order::user_id.eq(user.id))
        .filter(Order::status.ne(OrderStatus::Pending));

    let order_count = orders.clone().count().await?;
    let recent_orders = orders.order_by(Order::id.desc()).limit(3).get().await?;
    let to_arrive = Order::query()
        .filter(Order::user_id.eq(user.id))
        .filter(Order::status.is_in([OrderStatus::Paid, OrderStatus::Shipped]))
        .count()
        .await?;

    Ok(inertia::render(
        "account/Dashboard",
        props! {
            recentOrders => recent_orders,
            orderCount => order_count,
            toArrive => to_arrive,
            memberSince => &user.created_at,
        },
    ))
}
