use laravel::inertia::{self, Page, props};

use crate::models::{Product, ProductView};

pub async fn show() -> laravel::Result<Page> {
    let products = ProductView::many(Product::showcase(3).await?).await?;

    Ok(inertia::render("Home", props! { products }))
}
