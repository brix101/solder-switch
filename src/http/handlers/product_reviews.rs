use laravel::auth::Authenticated;
use laravel::inertia;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::{Product, Review, User};

#[laravel::input]
#[validate(authenticated)]
pub struct ReviewForm {
    #[validate(required, min_value(1), max_value(5), label = "rating")]
    pub rating: i32,
    #[validate(required, max_length(2000), label = "review")]
    pub body: String,
}

/// The customer's review of a keyboard they bought. Each customer has at most one per product.
pub async fn store(
    product: Product,
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<ReviewForm>,
) -> laravel::Result<Redirect> {
    laravel::abort_unless(Review::can_write(&user, &product).await?, 403)?;
    if Review::by(&user, &product).await?.is_some() {
        invalid!(body => "You've already reviewed this keyboard. Edit your review instead.");
    }

    create!(Review {
        product_id: product.id,
        user_id: user.id,
        rating: input.rating,
        body: input.body.trim(),
    })
    .await?;

    inertia::flash("success", "Thanks for your review!")?;

    Ok(Redirect::back())
}

pub async fn update(
    product: Product,
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<ReviewForm>,
) -> laravel::Result<Redirect> {
    let mut review = Review::by(&user, &product).await?.or_abort(404)?;

    update!(review {
        rating: input.rating,
        body: input.body.trim(),
    })
    .await?;

    inertia::flash("success", "Your review was updated.")?;

    Ok(Redirect::back())
}

pub async fn destroy(product: Product, Authenticated(user): Authenticated<User>) -> laravel::Result<Redirect> {
    let review = Review::by(&user, &product).await?.or_abort(404)?;
    review.delete().await?;

    inertia::flash("success", "Your review was deleted.")?;

    Ok(Redirect::back())
}
