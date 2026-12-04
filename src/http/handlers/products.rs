use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;

use crate::models::{Product, ProductPhoto, ProductView, RatingSummary, Review, User};

#[laravel::query]
pub struct ProductSearch {
    #[default]
    q: String,
}

/// The shop, or what the search box found: best matches first.
pub async fn index(Query(search): Query<ProductSearch>) -> laravel::Result<Page> {
    let terms = search.q.trim();
    let products = if terms.is_empty() {
        Product::query()
            .filter(Product::published.eq(true))
            .order_by(Product::name.asc())
            .get()
            .await?
    } else {
        Product::search(terms).get().await?
    };
    let products = ProductView::many(products).await?;

    Ok(inertia::render("products/Index", props! { products, "q" => terms }))
}

pub async fn show(product: Product, auth: Auth<User>) -> laravel::Result<Page> {
    laravel::abort_unless(product.published, 404)?;

    let reviews = Review::for_product(&product).await?;
    let rating = RatingSummary::of(&reviews);

    // What the visitor may do: write a review, or edit the one they wrote.
    let (my_review, can_review) = match auth.user().await? {
        Some(user) => match Review::by(&user, &product).await? {
            Some(review) => (Some(review), false),
            None => (None, Review::can_write(&user, &product).await?),
        },
        None => (None, false),
    };
    let my_review = my_review.map(|review| json!({ "rating": review.rating, "body": review.body }));

    let related = ProductView::many(product.related(4).await?).await?;
    let reviews = Review::views(&reviews).await?;
    let photos = ProductPhoto::views(&product.photos().await?).await?;
    let product = ProductView::new(product).await?;

    Ok(inertia::render(
        "products/Show",
        props! {
            product,
            photos,
            related,
            reviews,
            rating,
            myReview => my_review,
            canReview => can_review,
        },
    ))
}
