//! What each order email looks like, rendered in the browser instead of sent.

use laravel::prelude::*;

use crate::mail::{OrderConfirmation, OrderShipped};
use crate::models::Order;

pub async fn confirmation(order: Order) -> laravel::Result<OrderConfirmation> {
    let items = order.items().await?;

    Ok(OrderConfirmation::new(&order, &items))
}

pub async fn shipped(order: Order) -> laravel::Result<OrderShipped> {
    OrderShipped::new(&order).or_abort(404)
}
