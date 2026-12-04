use std::collections::HashMap;
use std::fmt;

use laravel::db::{self, col};
use laravel::model::{Faker, IntoCreate, create, factory, model, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{CartSummary, Product, User, shipping_rate};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum OrderStatus {
    /// Created at checkout, with its stock set aside; waiting for Stripe's webhook.
    #[default]
    Pending,
    Paid,
    Shipped,
    Delivered,
    /// Never paid (the Stripe session expired), or cancelled by an admin. Its stock is back on sale.
    Cancelled,
}

impl OrderStatus {
    pub const ALL: [Self; 5] = [
        Self::Pending,
        Self::Paid,
        Self::Shipped,
        Self::Delivered,
        Self::Cancelled,
    ];

    /// Orders the customer actually paid for: everything but pending and cancelled.
    pub const PAID_FOR: [Self; 3] = [Self::Paid, Self::Shipped, Self::Delivered];

    pub fn can_become(self, next: Self) -> bool {
        use OrderStatus::*;

        matches!(
            (self, next),
            (Pending, Paid | Cancelled) | (Paid, Shipped | Cancelled) | (Shipped, Delivered)
        )
    }

    pub fn transition_to(self, next: Self) -> Result<Self, InvalidTransition> {
        if self.can_become(next) {
            Ok(next)
        } else {
            Err(InvalidTransition { from: self, to: next })
        }
    }
}

impl fmt::Display for OrderStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Pending => "pending",
            Self::Paid => "paid",
            Self::Shipped => "shipped",
            Self::Delivered => "delivered",
            Self::Cancelled => "cancelled",
        })
    }
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
#[error("an order can't go from {from} to {to}")]
pub struct InvalidTransition {
    pub from: OrderStatus,
    pub to: OrderStatus,
}

/// Checkout found less stock than the cart asks for.
#[derive(Debug, PartialEq, Eq)]
pub struct OutOfStock {
    pub name: String,
    pub left: i32,
}

impl fmt::Display for OutOfStock {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.left {
            ..=0 => write!(f, "{} just sold out.", self.name),
            left => write!(f, "Only {left} of {} left. Your cart was updated.", self.name),
        }
    }
}

#[model]
pub struct Order {
    pub id: i64,
    pub user_id: Option<u64>,
    #[default]
    pub status: OrderStatus,
    pub email: Option<String>,
    /// Whole cents, after the discount.
    pub total: i64,
    pub discount_code: Option<String>,
    /// Whole cents taken off by `discount_code`.
    #[default]
    pub discount: i64,
    /// Whole cents charged for shipping, included in `total`.
    #[default]
    pub shipping_fee: i64,
    /// Where to send it: collected on Stripe's page and saved when the payment arrives.
    pub shipping_address: Option<ShippingAddress>,
    pub stripe_session_id: Option<String>,
    pub paid_at: Option<Timestamp>,
    pub tracking_number: Option<String>,
    pub shipped_at: Option<Timestamp>,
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
    /// Sets the cart's stock aside and saves a pending order with a copy of every line.
    ///
    /// The product rows stay locked until the transaction ends, so when two people check out the
    /// last keyboard at once, the second one waits, then sees it's gone.
    pub async fn place(
        cart: &CartSummary,
        user_id: Option<u64>,
    ) -> laravel::Result<Result<(Self, Vec<OrderItem>), OutOfStock>> {
        db::transaction(async |_tx| {
            let ids: Vec<i64> = cart.lines.iter().map(|line| line.product.product.id).collect();
            // Locking in id order means two checkouts never wait on each other in a circle.
            let products = Product::query()
                .filter(Product::id.is_in(&ids))
                .order_by(Product::id.asc())
                .lock_for_update()
                .get()
                .await?;

            let mut wanted = Vec::with_capacity(cart.lines.len());
            for line in &cart.lines {
                let quantity = i32::try_from(line.quantity).unwrap_or(i32::MAX);
                let product = products
                    .iter()
                    .find(|product| product.id == line.product.product.id && product.published);

                match product {
                    Some(product) if product.stock >= quantity => wanted.push((product, quantity)),
                    _ => {
                        return Ok(Err(OutOfStock {
                            name: line.product.product.name.clone(),
                            left: product.map_or(0, |product| product.stock),
                        }));
                    }
                }
            }

            let subtotal = wanted
                .iter()
                .map(|(product, quantity)| i64::from(product.price) * i64::from(*quantity))
                .sum::<i64>();
            // Worked out again from the locked prices, in case one changed since the cart loaded.
            let applied = cart.discount.as_ref().map(|applied| &applied.discount_code);
            let discount = applied.map_or(0, |code| code.amount_off(subtotal));
            let shipping_fee = shipping_rate();
            let order = create!(Order {
                user_id,
                total: subtotal - discount + shipping_fee,
                discount_code: applied.map(|code| code.code.clone()),
                discount,
                shipping_fee,
            })
            .await?;

            let mut items = Vec::with_capacity(wanted.len());
            for (product, quantity) in wanted {
                update!(Product::query().filter(Product::id.eq(product.id)) {
                    stock -= quantity,
                })
                .await?;

                items.push(
                    create!(OrderItem {
                        order_id: order.id,
                        product_id: product.id,
                        name: product.name.clone(),
                        price: product.price,
                        quantity,
                    })
                    .await?,
                );
            }

            Ok(Ok((order, items)))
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

    pub async fn for_stripe_session(stripe_session_id: &str) -> laravel::Result<Option<Self>> {
        Order::query()
            .filter(Order::stripe_session_id.eq(stripe_session_id))
            .first()
            .await
    }

    /// Marks the order for a Checkout session paid. Its stock was set aside at checkout.
    /// Returns `false` when it wasn't pending, so a repeated webhook changes nothing.
    pub async fn mark_paid(
        stripe_session_id: &str,
        email: Option<String>,
        shipping_address: Option<ShippingAddress>,
    ) -> laravel::Result<bool> {
        // One conditional UPDATE: only the first webhook finds the order still pending.
        let updated = update!(Order::query()
            .filter(Order::stripe_session_id.eq(stripe_session_id))
            .filter(Order::status.eq(OrderStatus::Pending))
        {
            status: OrderStatus::Paid,
            paid_at: laravel::now(),
            email: email.map(|email| email.to_lowercase()),
            shipping_address,
        })
        .await?;

        Ok(updated > 0)
    }

    /// Gives a verified account the orders placed as a guest with its email. Only a verified
    /// address counts: anyone can sign up with someone else's email. Returns how many were linked.
    pub async fn link_guest_orders(user: &User) -> laravel::Result<u64> {
        if user.email_verified_at.is_none() {
            return Ok(0);
        }

        update!(Order::query()
            .filter(Order::user_id.is_null())
            .filter(Order::email.eq(&user.email))
        {
            user_id: user.id,
        })
        .await
    }

    /// A guest order that was just paid goes straight to the verified account with its email,
    /// if there is one. Returns the order as it is now.
    pub async fn link_to_verified_account(self) -> laravel::Result<Order> {
        let (None, Some(email)) = (self.user_id, &self.email) else {
            return Ok(self);
        };
        let Some(user) = User::first_where(User::email.eq(email) & !User::email_verified_at.is_null()).await? else {
            return Ok(self);
        };

        Order::link_guest_orders(&user).await?;

        Ok(Order::find(self.id).await?.unwrap_or(self))
    }

    /// Cancels an unpaid order whose Checkout session expired and puts its stock back on sale.
    /// Returns `false` when it wasn't pending.
    pub async fn expire(stripe_session_id: &str) -> laravel::Result<bool> {
        db::transaction(async |_tx| {
            let updated = update!(Order::query()
                .filter(Order::stripe_session_id.eq(stripe_session_id))
                .filter(Order::status.eq(OrderStatus::Pending))
            {
                status: OrderStatus::Cancelled,
            })
            .await?;

            if updated == 0 {
                return Ok(false);
            }

            if let Some(order) = Order::for_stripe_session(stripe_session_id).await? {
                order.restock().await?;
            }

            Ok(true)
        })
        .await
    }

    /// Moves the order to `next`, if that's an allowed step: shipping records the tracking number,
    /// and cancelling puts the stock back. Refunds are made in Stripe's dashboard.
    pub async fn change_status(
        &self,
        next: OrderStatus,
        tracking_number: Option<String>,
    ) -> laravel::Result<Result<(), InvalidTransition>> {
        if let Err(invalid) = self.status.transition_to(next) {
            return Ok(Err(invalid));
        }

        db::transaction(async |_tx| {
            // Guarded by the status we read, so two admins can't cancel (and restock) twice.
            let updated = update!(Order::query()
                .filter(Order::id.eq(self.id))
                .filter(Order::status.eq(self.status))
            {
                status: next,
            })
            .await?;

            if updated == 0 {
                return Ok(Err(InvalidTransition {
                    from: self.status,
                    to: next,
                }));
            }

            match next {
                OrderStatus::Shipped => {
                    update!(Order::query().filter(Order::id.eq(self.id)) {
                        tracking_number: tracking_number.clone(),
                        shipped_at: laravel::now(),
                    })
                    .await?;
                }
                OrderStatus::Cancelled => self.restock().await?,
                _ => {}
            }

            Ok(Ok(()))
        })
        .await
    }

    async fn restock(&self) -> laravel::Result<()> {
        for item in self.items().await? {
            if let Some(product_id) = item.product_id {
                update!(Product::query().filter(Product::id.eq(product_id)) {
                    stock += item.quantity,
                })
                .await?;
            }
        }

        Ok(())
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

    pub fn status(self, status: OrderStatus) -> Self {
        self.state(move |order, _| order.status(status))
    }
}

#[cfg(test)]
mod tests {
    use super::OrderStatus::*;
    use super::*;

    #[test]
    fn only_the_allowed_steps_are_allowed() {
        let allowed = [
            (Pending, Paid),
            (Pending, Cancelled),
            (Paid, Shipped),
            (Paid, Cancelled),
            (Shipped, Delivered),
        ];

        for from in OrderStatus::ALL {
            for to in OrderStatus::ALL {
                assert_eq!(from.can_become(to), allowed.contains(&(from, to)), "{from:?} → {to:?}");
            }
        }
    }

    #[test]
    fn a_delivered_order_cannot_go_back_to_shipped() {
        assert_eq!(
            Delivered.transition_to(Shipped),
            Err(InvalidTransition {
                from: Delivered,
                to: Shipped
            })
        );
    }

    #[test]
    fn out_of_stock_messages() {
        let sold_out = OutOfStock {
            name: "Split 42".into(),
            left: 0,
        };
        let one_left = OutOfStock {
            name: "Split 42".into(),
            left: 1,
        };

        assert_eq!(sold_out.to_string(), "Split 42 just sold out.");
        assert_eq!(one_left.to_string(), "Only 1 of Split 42 left. Your cart was updated.");
    }
}

/// A postal address, as Stripe collected it on the payment page.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, db::Json)]
pub struct ShippingAddress {
    pub name: String,
    pub line1: String,
    pub line2: Option<String>,
    pub city: String,
    pub state: String,
    pub postal_code: String,
    /// Two-letter code, such as `US`.
    pub country: String,
}

impl ShippingAddress {
    /// The address as lines for a label: name, street, "City, ST 12345", country.
    pub fn lines(&self) -> Vec<String> {
        let mut lines = vec![self.name.clone(), self.line1.clone()];
        lines.extend(self.line2.clone().filter(|line| !line.is_empty()));
        lines.push(format!("{}, {} {}", self.city, self.state, self.postal_code));
        lines.push(self.country.clone());
        lines
    }
}

/// What a customer has bought: the orders they paid for, and those orders' total in cents.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Spending {
    pub orders: i64,
    pub spent: i64,
}

impl Spending {
    /// Each customer's spending, in one query. Customers with no paid orders aren't in the map.
    pub async fn of_customers(user_ids: &[u64]) -> laravel::Result<HashMap<u64, Spending>> {
        #[derive(db::FromRow)]
        struct Row {
            user_id: u64,
            orders: i64,
            spent: i64,
        }

        let rows: Vec<Row> = db::table("orders")
            .select((
                "user_id",
                col("*").count().alias("orders"),
                // `sum` of a bigint is a numeric in Postgres.
                db::raw!("coalesce(sum(total), 0)::bigint").alias("spent"),
            ))
            .filter(col("user_id").is_in(user_ids))
            .filter(col("status").is_in(OrderStatus::PAID_FOR))
            .group_by(["user_id"])
            .get()
            .await?;

        Ok(rows
            .into_iter()
            .map(|row| {
                (
                    row.user_id,
                    Spending {
                        orders: row.orders,
                        spent: row.spent,
                    },
                )
            })
            .collect())
    }

    pub async fn of(user: &User) -> laravel::Result<Spending> {
        Ok(Self::of_customers(&[user.id])
            .await?
            .remove(&user.id)
            .unwrap_or_default())
    }
}
