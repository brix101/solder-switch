use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::{Order, Product, Review, SocialAccount, Spending, User};

#[laravel::query]
pub struct CustomerSearch {
    #[default]
    q: String,
}

/// A row of the customers list.
#[derive(Serialize)]
struct CustomerRow {
    id: u64,
    name: String,
    email: String,
    verified: bool,
    is_admin: bool,
    google: bool,
    orders: i64,
    spent: i64,
    created_at: Timestamp,
}

#[derive(Serialize)]
struct CustomerReview {
    id: i64,
    rating: i32,
    body: String,
    product_name: Option<String>,
    product_slug: Option<String>,
    created_at: Timestamp,
}

/// Everyone with an account, newest first, or those whose name or email contains the search.
pub async fn index(Query(search): Query<CustomerSearch>) -> laravel::Result<Page> {
    let terms = search.q.trim();
    let mut users = User::query()
        .order_by(User::created_at.desc())
        .order_by(User::id.desc());
    if !terms.is_empty() {
        users = users.filter(User::name.contains(terms) | User::email.contains(terms));
    }
    let users = users.get().await?;

    let ids: Vec<u64> = users.iter().map(|user| user.id).collect();
    let spending = Spending::of_customers(&ids).await?;
    let with_google: Vec<u64> = SocialAccount::query()
        .filter(SocialAccount::user_id.is_in(&ids))
        .get()
        .await?
        .into_iter()
        .map(|account| account.user_id)
        .collect();

    let customers: Vec<CustomerRow> = users
        .into_iter()
        .map(|user| {
            let Spending { orders, spent } = spending.get(&user.id).copied().unwrap_or_default();
            CustomerRow {
                google: with_google.contains(&user.id),
                verified: user.email_verified_at.is_some(),
                id: user.id,
                name: user.name,
                email: user.email,
                is_admin: user.is_admin,
                orders,
                spent,
                created_at: user.created_at,
            }
        })
        .collect();

    Ok(inertia::render(
        "admin/customers/Index",
        props! { customers, "q" => terms },
    ))
}

pub async fn show(Authenticated(me): Authenticated<User>, user: User) -> laravel::Result<Page> {
    let spending = Spending::of(&user).await?;
    let orders = Order::query()
        .filter(Order::user_id.eq(user.id))
        .order_by(Order::id.desc())
        .get()
        .await?;
    let connections: Vec<&str> = SocialAccount::query()
        .filter(SocialAccount::user_id.eq(user.id))
        .get()
        .await?
        .iter()
        .map(|account| SocialAccount::provider_name(&account.provider))
        .collect();

    let reviews = Review::query()
        .filter(Review::user_id.eq(user.id))
        .order_by(Review::created_at.desc())
        .get()
        .await?;
    let product_ids: Vec<i64> = reviews.iter().map(|review| review.product_id).collect();
    let products = Product::query().filter(Product::id.is_in(&product_ids)).get().await?;
    let reviews: Vec<CustomerReview> = reviews
        .into_iter()
        .map(|review| {
            let product = products.iter().find(|product| product.id == review.product_id);
            CustomerReview {
                id: review.id,
                rating: review.rating,
                body: review.body,
                product_name: product.map(|product| product.name.clone()),
                product_slug: product.map(|product| product.slug.clone()),
                created_at: review.created_at,
            }
        })
        .collect();

    let is_me = user.id == me.id;
    let has_password = user.password.is_some();

    Ok(inertia::render(
        "admin/customers/Show",
        props! {
            customer => user,
            spending,
            orders,
            connections,
            reviews,
            isMe => is_me,
            hasPassword => has_password,
        },
    ))
}
