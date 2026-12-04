use app::models::{Order, OrderItem, OrderStatus, Product, User};
use laravel::model::create;
use laravel::testing::prelude::*;

/// One order containing `products`.
async fn ordered_together(products: &[&Product], status: OrderStatus) -> laravel::Result<()> {
    let order = Order::factory().status(status).create().await?;
    for product in products {
        create!(OrderItem {
            order_id: order.id,
            product_id: product.id,
            name: product.name.clone(),
            price: product.price,
            quantity: 1,
        })
        .await?;
    }
    Ok(())
}

fn page_url(product: &Product) -> String {
    format!("/products/{}", product.slug)
}

#[laravel::test]
async fn the_home_page_shows_featured_keyboards_first(app: Application) -> laravel::Result<()> {
    create!(Product::factory().published() { name: "Newest" }).await?;
    create!(Product::factory().published().featured() { name: "Picked" }).await?;
    create!(Product::factory().featured() { name: "Hidden pick", published: false }).await?;

    app.get("/")
        .await
        .assert_inertia()
        .component("Home")
        .has_count("products", 2)
        .equals("products.0.name", "Picked")
        .equals("products.0.featured", true)
        .equals("products.1.name", "Newest");

    Ok(())
}

#[laravel::test]
async fn the_home_page_shows_at_most_three(app: Application) -> laravel::Result<()> {
    Product::factory().published().count(5).create().await?;

    app.get("/").await.assert_inertia().has_count("products", 3);

    Ok(())
}

#[laravel::test]
async fn the_home_page_works_with_an_empty_shop(app: Application) {
    app.get("/").await.assert_inertia().has_count("products", 0);
}

#[laravel::test]
async fn suggestions_start_with_what_is_bought_together(app: Application) -> laravel::Result<()> {
    let split = create!(Product::factory().published() { name: "Split 42" }).await?;
    let keycaps = create!(Product::factory().published() { name: "Keycaps" }).await?;
    let cable = create!(Product::factory().published() { name: "Cable" }).await?;
    create!(Product::factory().published().featured() { name: "Picked" }).await?;

    ordered_together(&[&split, &cable], OrderStatus::Paid).await?;
    ordered_together(&[&split, &keycaps], OrderStatus::Delivered).await?;
    ordered_together(&[&split, &keycaps], OrderStatus::Shipped).await?;

    app.get(page_url(&split))
        .await
        .assert_inertia()
        .has_count("related", 3)
        // Bought with it twice, then once, then the featured one.
        .equals("related.0.name", "Keycaps")
        .equals("related.1.name", "Cable")
        .equals("related.2.name", "Picked");

    Ok(())
}

#[laravel::test]
async fn unpaid_orders_do_not_count_as_bought_together(app: Application) -> laravel::Result<()> {
    let split = create!(Product::factory().published() { name: "Split 42" }).await?;
    let abandoned = create!(Product::factory().published() { name: "Abandoned" }).await?;
    create!(Product::factory().published().featured() { name: "Picked" }).await?;

    for status in [OrderStatus::Pending, OrderStatus::Cancelled] {
        ordered_together(&[&split, &abandoned], status).await?;
    }

    app.get(page_url(&split))
        .await
        .assert_inertia()
        .equals("related.0.name", "Picked");

    Ok(())
}

#[laravel::test]
async fn suggestions_leave_out_the_product_itself_and_hidden_ones(app: Application) -> laravel::Result<()> {
    let split = create!(Product::factory().published().featured() { name: "Split 42" }).await?;
    let hidden = create!(Product::factory() { name: "Prototype", published: false }).await?;
    ordered_together(&[&split, &hidden], OrderStatus::Delivered).await?;

    app.get(page_url(&split)).await.assert_inertia().has_count("related", 0);

    Ok(())
}

#[laravel::test]
async fn suggestions_stop_at_four(app: Application) -> laravel::Result<()> {
    let split = Product::factory().published().create().await?;
    Product::factory().published().count(6).create().await?;

    app.get(page_url(&split)).await.assert_inertia().has_count("related", 4);

    Ok(())
}

#[laravel::test]
async fn admins_can_feature_a_product(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let fields = [
        ("name", "Corne V4"),
        ("slug", "corne-v4"),
        ("description", "A 42-key split."),
        ("price", "17900"),
        ("stock", "4"),
        ("published", "on"),
        ("featured", "on"),
    ];

    app.post("/admin/products")
        .acting_as(&admin)
        .form(fields)
        .await
        .assert_redirect_to("/admin/products");

    let product = Product::query()
        .filter(Product::slug.eq("corne-v4"))
        .first()
        .await?
        .expect("the product was created");
    assert!(product.featured);

    // Unticked boxes aren't sent, so saving without it un-features the product.
    app.put("/admin/products/corne-v4")
        .acting_as(&admin)
        .form(&fields[..6])
        .await
        .assert_redirect_to("/admin/products");

    assert!(!Product::find(product.id).await?.expect("the product exists").featured);

    Ok(())
}
