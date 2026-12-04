use laravel::inertia::{self, Page, props};

use crate::models::Product;

pub async fn index() -> laravel::Result<Page> {
    let products = Product::query()
        .filter(Product::published.eq(true))
        .order_by(Product::name.asc())
        .get()
        .await?;

    Ok(inertia::render("products/Index", props! { products }))
}

pub async fn show(product: Product) -> laravel::Result<Page> {
    laravel::abort_unless(product.published, 404)?;

    Ok(inertia::render("products/Show", props! { product }))
}
