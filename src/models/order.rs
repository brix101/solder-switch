use laravel::db;
use laravel::model::{Faker, IntoCreate, create, factory, model, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{CartSummary, Product};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum OrderStatus {
    /// Created at checkout; waiting for Stripe's webhook.
    #[default]
    Pending,
    Paid,
}

#[model]
pub struct Order {
    pub id: i64,
    pub user_id: Option<u64>,
    #[default]
    pub status: OrderStatus,
    pub email: Option<String>,
    /// Whole cents.
    pub total: i64,
    pub stripe_session_id: Option<String>,
    pub paid_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// A line of an order. The name and price are copied from the product at checkout, so the order
/// stays correct after the product changes or is deleted.
#[model]
pub struct OrderItem {
    pub id: i64,
    pub order_id: i64,
    pub product_id: Option<i64>,
    pub name: String,
    /// Whole cents, as charged.
    pub price: i32,
    pub quantity: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Order {
    /// Saves a pending order with a copy of every cart line.
    pub async fn place(cart: &CartSummary, user_id: Option<u64>) -> laravel::Result<(Self, Vec<OrderItem>)> {
        db::transaction(async |_tx| {
            let order = create!(Order {
                user_id,
                total: cart.total
            })
            .await?;

            let mut items = Vec::with_capacity(cart.lines.len());
            for line in &cart.lines {
                let product = &line.product.product;
                items.push(
                    create!(OrderItem {
                        order_id: order.id,
                        product_id: product.id,
                        name: product.name.clone(),
                        price: product.price,
                        quantity: i32::try_from(line.quantity).ok().or_abort(422)?,
                    })
                    .await?,
                );
            }

            Ok((order, items))
        })
        .await
    }

    pub async fn items(&self) -> laravel::Result<Vec<OrderItem>> {
        OrderItem::query()
            .filter(OrderItem::order_id.eq(self.id))
            .order_by(OrderItem::id.asc())
            .get()
            .await
    }

    /// Marks the order for a Checkout session paid and takes its items out of stock.
    /// Returns `false` when it was already paid, so a repeated webhook changes nothing.
    pub async fn mark_paid(stripe_session_id: &str, email: Option<String>) -> laravel::Result<bool> {
        db::transaction(async |_tx| {
            // One conditional UPDATE: only the first webhook finds the order still pending.
            let updated = update!(Order::query()
                .filter(Order::stripe_session_id.eq(stripe_session_id))
                .filter(Order::status.eq(OrderStatus::Pending))
            {
                status: OrderStatus::Paid,
                paid_at: laravel::now(),
                email: email.clone(),
            })
            .await?;

            if updated == 0 {
                return Ok(false);
            }

            let order = Order::query()
                .filter(Order::stripe_session_id.eq(stripe_session_id))
                .first()
                .await?
                .or_abort(404)?;

            for item in order.items().await? {
                if let Some(product_id) = item.product_id {
                    update!(Product::query().filter(Product::id.eq(product_id)) {
                        stock -= item.quantity,
                    })
                    .await?;
                }
            }

            Ok(true)
        })
        .await
    }
}

#[factory(Order)]
pub struct OrderFactory;

impl OrderFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Order> {
        create!(Order {
            total: fake.number(5_000..=40_000),
            stripe_session_id: format!("cs_test_{}", fake.unique().slug()),
        })
    }
}
