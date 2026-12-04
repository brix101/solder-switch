use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use serde_json::json;

use crate::models::{Product, ProductView, RatingSummary, Review, User};

pub async fn index() -> laravel::Result<Page> {
    let products = Product::query()
        .filter(Product::published.eq(true))
        .order_by(Product::name.asc())
        .get()
        .await?;
    let products = ProductView::many(products).await?;

    Ok(inertia::render("products/Index", props! { products }))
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

    let reviews = Review::views(&reviews).await?;
    let product = ProductView::new(product).await?;

    Ok(inertia::render(
        "products/Show",
        props! {
            product,
            reviews,
            rating,
            myReview => my_review,
            canReview => can_review,
        },
    ))
}
