use app::models::Product;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_shop_lists_only_published_products(app: Application) -> laravel::Result<()> {
    let published = Product::factory().published().create().await?;
    Product::factory().create().await?;

    app.get("/products")
        .await
        .assert_ok()
        .assert_inertia()
        .component("products/Index")
        .has_count("products", 1)
        .equals("products.0.slug", published.slug.as_str());

    Ok(())
}

#[laravel::test]
async fn the_shop_lists_products_by_name(app: Application) -> laravel::Result<()> {
    create!(Product::factory().published() { name: "Zeta" }).await?;
    create!(Product::factory().published() { name: "Alpha" }).await?;

    app.get("/products")
        .await
        .assert_inertia()
        .equals("products.0.name", "Alpha")
        .equals("products.1.name", "Zeta");

    Ok(())
}

#[laravel::test]
async fn a_published_product_has_its_own_page(app: Application) -> laravel::Result<()> {
    let product = create!(Product::factory().published() {
        name: "Split 42",
        slug: "split-42",
        price: 18_900,
    })
    .await?;

    app.get("/products/split-42")
        .await
        .assert_ok()
        .assert_inertia()
        .component("products/Show")
        .equals("product.name", product.name.as_str())
        .equals("product.price", 18_900);

    Ok(())
}

#[laravel::test]
async fn unpublished_products_are_not_found(app: Application) -> laravel::Result<()> {
    let hidden = Product::factory().create().await?;

    app.get(format!("/products/{}", hidden.slug)).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn unknown_products_are_not_found(app: Application) {
    app.get("/products/no-such-keyboard").await.assert_not_found();
}
