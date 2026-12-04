use laravel::inertia::{self, Page, props};
use serde_json::json;

use crate::models::Product;

pub async fn show() -> laravel::Result<Page> {
    let published = Product::published.eq(true);

    let stats = json!({
        "products": Product::query().count().await?,
        "published": Product::query().filter(published.clone()).count().await?,
        "outOfStock": Product::query().filter(published & Product::stock.eq(0)).count().await?,
    });

    Ok(inertia::render("admin/Dashboard", props! { stats }))
}
