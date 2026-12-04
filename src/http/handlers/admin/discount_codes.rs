use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::invalid;
use serde_json::json;

use crate::models::{DiscountCode, DiscountKind, Order, OrderStatus};

#[laravel::input]
#[validate(authenticated)]
pub struct NewDiscountCode {
    // Letters, digits and dashes, such as `SPRING-10`.
    #[transform(uppercase)]
    #[validate(
        required,
        max_length(64),
        regex(r"\A[A-Z0-9]+(?:-[A-Z0-9]+)*\z"),
        unique(DiscountCode::code)
    )]
    pub code: String,
    pub kind: DiscountKind,
    /// A percentage for `percent`, whole cents for `fixed` (the form converts dollars).
    #[validate(required, min_value(1))]
    pub value: i32,
    #[validate(today_or_after, label = "last day")]
    pub expires_on: Option<Date>,
}

pub async fn index() -> laravel::Result<Page> {
    let codes = DiscountCode::query().order_by(DiscountCode::id.desc()).get().await?;
    let today = laravel::now().date();

    let mut rows = Vec::with_capacity(codes.len());
    for code in codes {
        // Paid orders only: pending checkouts may never be paid, and cancelled ones don't count.
        let uses = Order::query()
            .filter(Order::discount_code.eq(&code.code))
            .filter(Order::status.is_in([OrderStatus::Paid, OrderStatus::Shipped, OrderStatus::Delivered]))
            .count()
            .await?;
        rows.push(json!({
            "id": code.id,
            "code": code.code,
            "label": code.label(),
            "expiresOn": code.expires_on,
            "expired": code.expires_on.is_some_and(|last_day| last_day < today),
            "uses": uses,
        }));
    }

    Ok(inertia::render("admin/discount-codes/Index", props! { codes => rows }))
}

pub async fn store(Valid(input): Valid<NewDiscountCode>) -> laravel::Result<Redirect> {
    if input.kind == DiscountKind::Percent && input.value > 100 {
        invalid!(value => "A percentage can't be more than 100.");
    }

    let code = create!(DiscountCode {
        code: input.code,
        kind: input.kind,
        value: input.value,
        expires_on: input.expires_on,
    })
    .await?;

    inertia::flash("success", format!("{} was added: {}.", code.code, code.label()))?;

    Ok(redirect!(index))
}

/// Orders that used the code keep their copy of it and their discount.
pub async fn destroy(discount_code: DiscountCode) -> laravel::Result<Redirect> {
    let code = discount_code.code.clone();
    discount_code.delete().await?;

    inertia::flash(
        "success",
        format!("{code} was deleted. Carts that had it lose the discount."),
    )?;

    Ok(redirect!(index))
}
