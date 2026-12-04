use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::Product;

// Slugs are lowercase words joined by dashes, such as `split-42`.
#[laravel::input(fills = Product)]
#[validate(authenticated)]
pub struct NewProduct {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(
        required,
        max_length(255),
        regex(r"\A[a-z0-9]+(?:-[a-z0-9]+)*\z"),
        unique(Product::slug)
    )]
    pub slug: String,
    #[validate(required)]
    pub description: String,
    #[validate(required, min_value(1))]
    pub price: i32,
    #[validate(required, min_value(0))]
    pub stock: i32,
    #[serde(default)]
    pub published: bool,
}

/// The same fields as `NewProduct`, but the slug may keep its current value.
#[laravel::input(fills = Product)]
#[validate(authenticated)]
pub struct UpdateProduct {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(
        required,
        max_length(255),
        regex(r"\A[a-z0-9]+(?:-[a-z0-9]+)*\z"),
        unique(Product::slug, ignore = route("product"))
    )]
    pub slug: String,
    #[validate(required)]
    pub description: String,
    #[validate(required, min_value(1))]
    pub price: i32,
    #[validate(required, min_value(0))]
    pub stock: i32,
    #[serde(default)]
    pub published: bool,
}

pub async fn index() -> laravel::Result<Page> {
    let products = Product::query().order_by(Product::name.asc()).get().await?;

    Ok(inertia::render("admin/products/Index", props! { products }))
}

pub async fn create() -> Page {
    inertia::render("admin/products/Create", props! {})
}

pub async fn store(Valid(input): Valid<NewProduct>) -> laravel::Result<Redirect> {
    let product = create!(Product { ..input }).await?;

    inertia::flash("success", format!("{} was added.", product.name))?;

    Ok(redirect!(index))
}

pub async fn edit(product: Product) -> Page {
    inertia::render("admin/products/Edit", props! { product })
}

pub async fn update(mut product: Product, Valid(input): Valid<UpdateProduct>) -> laravel::Result<Redirect> {
    update!(product { ..input }).await?;

    inertia::flash("success", format!("{} was saved.", product.name))?;

    Ok(redirect!(index))
}

pub async fn destroy(product: Product) -> laravel::Result<Redirect> {
    let name = product.name.clone();
    product.delete().await?;

    inertia::flash("success", format!("{name} was deleted."))?;

    Ok(redirect!(index))
}
