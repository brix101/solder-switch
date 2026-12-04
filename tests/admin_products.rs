use app::models::{Product, User};
use laravel::model::create;
use laravel::testing::prelude::*;

fn new_product() -> [(&'static str, &'static str); 6] {
    [
        ("name", "Corne V4"),
        ("slug", "corne-v4"),
        ("description", "A 42-key split."),
        ("price", "17900"),
        ("stock", "4"),
        ("published", "on"),
    ]
}

#[laravel::test]
async fn regular_users_cannot_manage_products(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let product = Product::factory().create().await?;
    let url = format!("/admin/products/{}", product.slug);

    app.get("/admin/products").acting_as(&user).await.assert_forbidden();
    app.get("/admin/products/create")
        .acting_as(&user)
        .await
        .assert_forbidden();
    app.post("/admin/products")
        .acting_as(&user)
        .form(new_product())
        .await
        .assert_forbidden();
    app.put(&url)
        .acting_as(&user)
        .form(new_product())
        .await
        .assert_forbidden();
    app.delete(&url).acting_as(&user).await.assert_forbidden();

    app.get(format!("/products/{}", product.slug)).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn admins_see_every_product_including_hidden_ones(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    Product::factory().published().create().await?;
    Product::factory().create().await?;

    app.get("/admin/products")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("admin/products/Index")
        .has_count("products", 2);

    Ok(())
}

#[laravel::test]
async fn the_dashboard_counts_products(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    Product::factory().published().create().await?;
    Product::factory().published().out_of_stock().create().await?;
    Product::factory().create().await?;

    app.get("/admin")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("admin/Dashboard")
        .equals("stats.products", 3)
        .equals("stats.published", 2)
        .equals("stats.outOfStock", 1);

    Ok(())
}

#[laravel::test]
async fn admins_can_add_a_product(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.post("/admin/products")
        .acting_as(&admin)
        .form(new_product())
        .await
        .assert_redirect_to("/admin/products");

    app.get("/products/corne-v4")
        .await
        .assert_ok()
        .assert_inertia()
        .equals("product.name", "Corne V4")
        .equals("product.price", 17_900)
        .equals("product.stock", 4);

    Ok(())
}

#[laravel::test]
async fn invalid_products_are_rejected(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.post("/admin/products")
        .acting_as(&admin)
        .form([
            ("name", ""),
            ("slug", "Not A Slug!"),
            ("description", ""),
            ("price", "0"),
            ("stock", "-1"),
        ])
        .await
        .assert_invalid(&["name", "slug", "description", "price", "stock"]);

    Ok(())
}

#[laravel::test]
async fn slugs_must_be_unique(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    create!(Product::factory() { slug: "corne-v4" }).await?;

    app.post("/admin/products")
        .acting_as(&admin)
        .form(new_product())
        .await
        .assert_invalid(&["slug"]);

    Ok(())
}

#[laravel::test]
async fn admins_can_edit_a_product_and_keep_its_slug(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    create!(Product::factory() { slug: "corne-v4" }).await?;

    app.get("/admin/products/corne-v4/edit")
        .acting_as(&admin)
        .await
        .assert_ok();

    app.put("/admin/products/corne-v4")
        .acting_as(&admin)
        .form(new_product())
        .await
        .assert_valid(&["slug"])
        .assert_redirect_to("/admin/products");

    app.get("/products/corne-v4")
        .await
        .assert_inertia()
        .equals("product.price", 17_900);

    Ok(())
}

#[laravel::test]
async fn admins_can_delete_a_product(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let product = Product::factory().published().create().await?;

    app.delete(format!("/admin/products/{}", product.slug))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/products");

    app.get(format!("/products/{}", product.slug)).await.assert_not_found();

    Ok(())
}
