//! The shop's emails. In development `MAIL_MAILER=log` writes them to the log instead of sending.

use laravel::mail::{self, Mailable};
use laravel::url;
use serde::Serialize;

use crate::models::{Order, OrderItem, Product, User};

#[derive(Serialize)]
pub struct MailLine {
    pub name: String,
    pub quantity: i32,
    pub total: String,
}

#[derive(Mailable)]
#[mail(subject = "Order #{order_id} is confirmed")]
pub struct OrderConfirmation {
    pub order_id: i64,
    pub lines: Vec<MailLine>,
    /// Such as "SPRING-10: −$18.90". `None` when the order had no code.
    pub discount: Option<String>,
    /// Such as "$15.00", or "Free".
    pub shipping: String,
    /// Where it's going, one line each. Empty if Stripe sent no address.
    pub address: Vec<String>,
    pub total: String,
    /// The order's page. Only orders placed while logged in have one the customer can open.
    pub url: Option<String>,
    pub shop_url: String,
}

impl OrderConfirmation {
    pub fn new(order: &Order, items: &[OrderItem]) -> Self {
        let lines = items
            .iter()
            .map(|item| MailLine {
                name: item.name.clone(),
                quantity: item.quantity,
                total: money(i64::from(item.price) * i64::from(item.quantity)),
            })
            .collect();

        Self {
            order_id: order.id,
            lines,
            discount: (order.discount > 0).then(|| {
                format!(
                    "{}: −{}",
                    order.discount_code.as_deref().unwrap_or("Discount"),
                    money(order.discount)
                )
            }),
            shipping: if order.shipping_fee > 0 {
                money(order.shipping_fee)
            } else {
                "Free".to_owned()
            },
            address: order
                .shipping_address
                .as_ref()
                .map(|address| address.lines())
                .unwrap_or_default(),
            total: money(order.total),
            url: order_url(order),
            shop_url: url::to("/products"),
        }
    }

    pub async fn queue_for(order: &Order) -> laravel::Result<()> {
        let Some(email) = &order.email else {
            tracing::warn!(order = order.id, "paid order has no email; skipped the confirmation");
            return Ok(());
        };

        let items = order.items().await?;
        mail::to(email.as_str()).queue(Self::new(order, &items)).await?;

        Ok(())
    }
}

#[derive(Mailable)]
#[mail(subject = "Order #{order_id} has shipped")]
pub struct OrderShipped {
    pub order_id: i64,
    pub tracking_number: String,
    pub url: Option<String>,
}

impl OrderShipped {
    /// `None` when the order has no tracking number, so it hasn't shipped.
    pub fn new(order: &Order) -> Option<Self> {
        Some(Self {
            order_id: order.id,
            tracking_number: order.tracking_number.clone()?,
            url: order_url(order),
        })
    }

    pub async fn queue_for(order: &Order) -> laravel::Result<()> {
        let (Some(email), Some(shipped)) = (&order.email, Self::new(order)) else {
            tracing::warn!(
                order = order.id,
                "shipped order has no email or tracking number; skipped the email"
            );
            return Ok(());
        };

        mail::to(email.as_str()).queue(shipped).await?;

        Ok(())
    }
}

fn order_url(order: &Order) -> Option<String> {
    order.user_id.map(|_| url::to(&format!("/orders/{}", order.id)))
}

/// Cents as US dollars: 189000 is "$1,890.00".
pub fn money(cents: i64) -> String {
    let sign = if cents < 0 { "-" } else { "" };
    let cents = cents.unsigned_abs();
    let dollars = (cents / 100).to_string();

    let mut grouped = String::with_capacity(dollars.len() + dollars.len() / 3);
    for (index, digit) in dollars.chars().enumerate() {
        if index > 0 && (dollars.len() - index).is_multiple_of(3) {
            grouped.push(',');
        }
        grouped.push(digit);
    }

    format!("{sign}${grouped}.{:02}", cents % 100)
}

#[cfg(test)]
mod tests {
    use super::money;

    #[test]
    fn money_formats_cents_as_dollars() {
        assert_eq!(money(0), "$0.00");
        assert_eq!(money(5), "$0.05");
        assert_eq!(money(18_900), "$189.00");
        assert_eq!(money(189_000), "$1,890.00");
        assert_eq!(money(123_456_789), "$1,234,567.89");
        assert_eq!(money(-2_550), "-$25.50");
    }
}

#[derive(Clone, Serialize)]
pub struct StockLine {
    pub name: String,
    pub stock: i32,
    /// The product's admin page, to restock it.
    pub url: String,
}

/// The morning email to admins listing keyboards that are about to sell out.
#[derive(Clone, Mailable)]
#[mail(subject = "Low stock: {keyboards}")]
pub struct LowStockAlert {
    /// Such as "1 keyboard" or "3 keyboards".
    pub keyboards: String,
    pub threshold: i32,
    pub products: Vec<StockLine>,
}

impl LowStockAlert {
    pub fn new(products: &[Product], threshold: i32) -> Self {
        Self {
            keyboards: keyboards(products.len()),
            threshold,
            products: products
                .iter()
                .map(|product| StockLine {
                    name: product.name.clone(),
                    stock: product.stock,
                    url: url::to(&format!("/admin/products/{}/edit", product.slug)),
                })
                .collect(),
        }
    }

    pub async fn queue_for(&self, admin: &User) -> laravel::Result<()> {
        mail::to(&admin.email).queue(self.clone()).await
    }
}

/// "1 keyboard", "3 keyboards".
pub fn keyboards(count: usize) -> String {
    match count {
        1 => "1 keyboard".to_owned(),
        count => format!("{count} keyboards"),
    }
}
