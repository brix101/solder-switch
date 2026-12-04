use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::{Map, Value};

use crate::mail::OrderShipped;
use crate::models::{Order, OrderStatus, User};

#[laravel::query]
pub struct OrderFilters {
    status: Option<OrderStatus>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateOrder {
    #[validate(required)]
    pub status: OrderStatus,
    #[validate(
        required_if(status, "shipped").message("Add a tracking number to ship the order."),
        max_length(255)
    )]
    pub tracking_number: Option<String>,
}

pub async fn index(Query(filters): Query<OrderFilters>) -> laravel::Result<Page> {
    let mut orders = Order::query().order_by(Order::id.desc());
    if let Some(status) = filters.status {
        orders = orders.filter(Order::status.eq(status));
    }
    let orders = orders.get().await?;

    let mut counts = Map::new();
    for status in OrderStatus::ALL {
        let count = Order::query().filter(Order::status.eq(status)).count().await?;
        counts.insert(status.to_string(), Value::from(count));
    }

    Ok(inertia::render(
        "admin/orders/Index",
        props! { orders, status => filters.status, counts },
    ))
}

pub async fn show(order: Order) -> laravel::Result<Page> {
    let items = order.items().await?;
    let customer = match order.user_id {
        Some(user_id) => User::find(user_id).await?.map(|user| user.name),
        None => None,
    };

    Ok(inertia::render("admin/orders/Show", props! { order, items, customer }))
}

pub async fn update(order: Order, Valid(input): Valid<UpdateOrder>) -> laravel::Result<Redirect> {
    match order.change_status(input.status, input.tracking_number).await? {
        Ok(()) => {
            if input.status == OrderStatus::Shipped
                && let Some(order) = Order::find(order.id).await?
            {
                OrderShipped::queue_for(&order).await?;
            }
            inertia::flash("success", format!("Order #{} is now {}.", order.id, input.status))?;
        }
        Err(invalid) => inertia::flash(
            "error",
            format!("Order #{} can't go from {} to {}.", order.id, invalid.from, invalid.to),
        )?,
    }

    Ok(Redirect::back())
}
