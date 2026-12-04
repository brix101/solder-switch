use laravel::db::seeder;
use laravel::model::row;

use crate::models::Product;

/// The sample keyboards from the landing page. Upserts by slug, so it's safe to run again.
#[seeder]
pub async fn products() -> laravel::Result<()> {
    let products = row!([
        Product {
            name: "Split 42",
            slug: "split-42",
            description: "A compact column-staggered split for touch typists. Thumb clusters, hot-swap sockets and a low-profile case.",
            price: 18_900,
            stock: 5,
            published: true,
            featured: true,
        },
        Product {
            name: "Trackball Split",
            slug: "trackball-split",
            description: "A split keyboard with an optical trackball in the right half, so your hands never leave the keys.",
            price: 26_900,
            stock: 3,
            published: true,
            featured: false,
        },
        Product {
            name: "Sixty-Five",
            slug: "sixty-five",
            description: "A 65% board with arrow keys in a small footprint. Hot-swap, so you can try switches without soldering.",
            price: 15_900,
            stock: 0,
            published: false,
            featured: false,
        },
    ]);

    // `featured` is set on insert only, so running it again keeps the admin's picks.
    Product::upsert(
        products,
        [Product::slug],
        (
            Product::name,
            Product::description,
            Product::price,
            Product::stock,
            Product::published,
        ),
    )
    .await?;

    Ok(())
}
