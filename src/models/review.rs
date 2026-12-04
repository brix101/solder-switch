use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::{Order, OrderItem, OrderStatus, Product, User};

#[model]
pub struct Review {
    pub id: i64,
    pub product_id: i64,
    pub user_id: u64,
    /// 1 to 5 stars.
    pub rating: i32,
    pub body: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[belongs_to]
    pub product: BelongsTo<Product>,
    #[belongs_to]
    pub user: BelongsTo<User>,
}

/// A review as the product page shows it, with the reviewer's short name.
#[derive(Serialize)]
pub struct ReviewView {
    pub id: i64,
    pub author: String,
    pub rating: i32,
    pub body: String,
    pub created_at: Timestamp,
}

/// The stars at the top of the reviews.
#[derive(Serialize, Default)]
pub struct RatingSummary {
    /// Rounded to one decimal, such as 4.3. `None` with no reviews.
    pub average: Option<f64>,
    pub count: usize,
}

impl Review {
    pub async fn for_product(product: &Product) -> laravel::Result<Vec<Review>> {
        Review::query()
            .filter(Review::product_id.eq(product.id))
            .order_by(Review::created_at.desc())
            .get()
            .await
    }

    pub async fn by(user: &User, product: &Product) -> laravel::Result<Option<Review>> {
        Review::first_where(Review::product_id.eq(product.id) & Review::user_id.eq(user.id)).await
    }

    /// Whether `user` bought `product` and it has shipped, so they have it (or soon will) and can
    /// say what it's like. Paid but unshipped, cancelled and unpaid orders don't count.
    pub async fn can_write(user: &User, product: &Product) -> laravel::Result<bool> {
        let order_ids: Vec<i64> = Order::query()
            .filter(Order::user_id.eq(user.id))
            .filter(Order::status.is_in([OrderStatus::Shipped, OrderStatus::Delivered]))
            .get()
            .await?
            .into_iter()
            .map(|order| order.id)
            .collect();
        if order_ids.is_empty() {
            return Ok(false);
        }

        OrderItem::query()
            .filter(OrderItem::order_id.is_in(&order_ids))
            .filter(OrderItem::product_id.eq(product.id))
            .exists()
            .await
    }

    pub async fn views(reviews: &[Review]) -> laravel::Result<Vec<ReviewView>> {
        let user_ids: Vec<u64> = reviews.iter().map(|review| review.user_id).collect();
        let users = User::query().filter(User::id.is_in(&user_ids)).get().await?;

        Ok(reviews
            .iter()
            .map(|review| ReviewView {
                id: review.id,
                author: users
                    .iter()
                    .find(|user| user.id == review.user_id)
                    .map_or_else(|| "A customer".to_owned(), |user| short_name(&user.name)),
                rating: review.rating,
                body: review.body.clone(),
                created_at: review.created_at,
            })
            .collect())
    }
}

impl RatingSummary {
    pub fn of(reviews: &[Review]) -> Self {
        if reviews.is_empty() {
            return Self::default();
        }
        let total: i32 = reviews.iter().map(|review| review.rating).sum();
        let average = f64::from(total) / reviews.len() as f64;

        Self {
            average: Some((average * 10.0).round() / 10.0),
            count: reviews.len(),
        }
    }
}

/// "Ada Lovelace" becomes "Ada L.", so a review doesn't publish the customer's full name.
pub fn short_name(name: &str) -> String {
    let mut words = name.split_whitespace();
    let Some(first) = words.next() else {
        return "A customer".to_owned();
    };
    match words.last().and_then(|last| last.chars().next()) {
        Some(initial) => format!("{first} {}.", initial.to_uppercase()),
        None => first.to_owned(),
    }
}

#[factory(Review)]
pub struct ReviewFactory;

impl ReviewFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Review> {
        create!(Review {
            product: Product::factory(),
            user: User::factory(),
            rating: fake.number(1..=5),
            body: fake.sentence(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::short_name;

    #[test]
    fn short_names_keep_the_first_name_and_an_initial() {
        assert_eq!(short_name("Ada Lovelace"), "Ada L.");
        assert_eq!(short_name("Grace Brewster Hopper"), "Grace H.");
        assert_eq!(short_name("cher"), "cher");
        assert_eq!(short_name("ada lovelace"), "ada L.");
        assert_eq!(short_name("  "), "A customer");
    }
}
