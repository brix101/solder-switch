use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::{Cart, DiscountCode};

#[laravel::input]
#[validate(anyone)]
pub struct ApplyDiscount {
    #[transform(uppercase)]
    #[validate(required, max_length(64))]
    pub code: String,
}

/// Applies a discount code to the cart. A new code replaces the one already there.
pub async fn store(session: Session, Valid(input): Valid<ApplyDiscount>) -> laravel::Result<Redirect> {
    let Some(code) = DiscountCode::find_usable(&input.code).await? else {
        invalid!(code => "That code doesn't exist or has expired.");
    };

    Cart::apply_discount(&session, &code);
    inertia::flash("success", format!("{} applied: {}.", code.code, code.label()))?;

    Ok(Redirect::back())
}

pub async fn destroy(session: Session) -> laravel::Result<Redirect> {
    Cart::remove_discount(&session);

    Ok(Redirect::back())
}
