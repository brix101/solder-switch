use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};

use crate::models::{Order, OrderStatus, User};

/// A customer's own orders. Unpaid checkouts (`Pending`) aren't orders yet, so they're left out.
pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    let orders = Order::query()
        .filter(Order::user_id.eq(user.id))
        .filter(Order::status.ne(OrderStatus::Pending))
        .order_by(Order::id.desc())
        .get()
        .await?;

    Ok(inertia::render("orders/Index", props! { orders }))
}

pub async fn show(user: Authenticated<User>, order: Order) -> laravel::Result<Page> {
    // Someone else's order is a 404, not a 403, so order ids can't be probed.
    laravel::abort_unless(
        order.user_id == Some(user.id) && order.status != OrderStatus::Pending,
        404,
    )?;

    let items = order.items().await?;

    Ok(inertia::render("orders/Show", props! { order, items }))
}
