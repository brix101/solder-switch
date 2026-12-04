use app::models::{Cart, Product};
use laravel::model::create;
use laravel::testing::prelude::*;

fn cart_of(items: &[(&Product, u32)]) -> Cart {
    let mut cart = Cart::default();
    for (product, quantity) in items {
        cart.add(product.id, *quantity, u32::MAX);
    }
    cart
}

fn item_url(product: &Product) -> String {
    format!("/cart/items/{}", product.slug)
}

#[laravel::test]
async fn adding_a_product_puts_it_in_the_cart(app: Application) -> laravel::Result<()> {
    let product = create!(Product::factory().published() { stock: 5 }).await?;

    app.post(item_url(&product))
        .from(&format!("/products/{}", product.slug))
        .form([("quantity", "2")])
        .await
        .assert_redirect_back_without_errors()
        .assert_session_has("cart", cart_of(&[(&product, 2)]));

    Ok(())
}

#[laravel::test]
async fn adding_again_adds_to_the_quantity(app: Application) -> laravel::Result<()> {
    let product = create!(Product::factory().published() { stock: 5 }).await?;

    app.post(item_url(&product))
        .with_session(json!({ "cart": cart_of(&[(&product, 1)]) }))
        .form([("quantity", "2")])
        .await
        .assert_session_has("cart", cart_of(&[(&product, 3)]));

    Ok(())
}

#[laravel::test]
async fn adding_more_than_the_stock_is_rejected(app: Application) -> laravel::Result<()> {
    let product = create!(Product::factory().published() { stock: 3 }).await?;
    let in_cart = cart_of(&[(&product, 2)]);

    app.post(item_url(&product))
        .from(&format!("/products/{}", product.slug))
        .with_session(json!({ "cart": &in_cart }))
        .form([("quantity", "2")])
        .await
        .assert_redirect_back_with_errors(&["quantity"])
        .assert_session_has("cart", &in_cart);

    Ok(())
}

#[laravel::test]
async fn sold_out_products_cannot_be_added(app: Application) -> laravel::Result<()> {
    let product = Product::factory().published().out_of_stock().create().await?;

    app.post(item_url(&product))
        .from(&format!("/products/{}", product.slug))
        .form([("quantity", "1")])
        .await
        .assert_redirect_back_with_errors(&["quantity"])
        .assert_session_missing("cart");

    Ok(())
}

#[laravel::test]
async fn unpublished_products_cannot_be_added(app: Application) -> laravel::Result<()> {
    let product = create!(Product::factory() { stock: 5 }).await?;

    app.post(item_url(&product))
        .form([("quantity", "1")])
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn changing_the_quantity_replaces_it(app: Application) -> laravel::Result<()> {
    let product = create!(Product::factory().published() { stock: 5 }).await?;

    app.put(item_url(&product))
        .from("/cart")
        .with_session(json!({ "cart": cart_of(&[(&product, 1)]) }))
        .form([("quantity", "4")])
        .await
        .assert_redirect_back_without_errors()
        .assert_session_has("cart", cart_of(&[(&product, 4)]));

    Ok(())
}

#[laravel::test]
async fn changing_the_quantity_past_the_stock_is_rejected(app: Application) -> laravel::Result<()> {
    let product = create!(Product::factory().published() { stock: 3 }).await?;

    app.put(item_url(&product))
        .from("/cart")
        .with_session(json!({ "cart": cart_of(&[(&product, 1)]) }))
        .form([("quantity", "4")])
        .await
        .assert_redirect_back_with_errors(&["quantity"])
        .assert_session_has("cart", cart_of(&[(&product, 1)]));

    Ok(())
}

#[laravel::test]
async fn a_quantity_of_zero_removes_the_item(app: Application) -> laravel::Result<()> {
    let product = create!(Product::factory().published() { stock: 5 }).await?;

    app.put(item_url(&product))
        .with_session(json!({ "cart": cart_of(&[(&product, 2)]) }))
        .form([("quantity", "0")])
        .await
        .assert_session_missing("cart");

    Ok(())
}

#[laravel::test]
async fn removing_an_item_takes_it_out(app: Application) -> laravel::Result<()> {
    let split = create!(Product::factory().published() { stock: 5 }).await?;
    let corne = create!(Product::factory().published() { stock: 5 }).await?;

    app.delete(item_url(&split))
        .with_session(json!({ "cart": cart_of(&[(&split, 2), (&corne, 1)]) }))
        .await
        .assert_session_has("cart", cart_of(&[(&corne, 1)]));

    Ok(())
}

#[laravel::test]
async fn the_cart_page_shows_line_and_grand_totals(app: Application) -> laravel::Result<()> {
    let alpha = create!(Product::factory().published() { name: "Alpha", price: 10_000, stock: 5 }).await?;
    let beta = create!(Product::factory().published() { name: "Beta", price: 2_500, stock: 5 }).await?;

    app.get("/cart")
        .with_session(json!({ "cart": cart_of(&[(&alpha, 2), (&beta, 1)]) }))
        .await
        .assert_ok()
        .assert_inertia()
        .component("cart/Show")
        .has_count("cart.lines", 2)
        .equals("cart.lines.0.product.name", "Alpha")
        .equals("cart.lines.0.line_total", 20_000)
        .equals("cart.lines.1.line_total", 2_500)
        .equals("cart.count", 3)
        .equals("cart.subtotal", 22_500)
        .equals("cart.shipping", 1_500)
        .equals("cart.total", 24_000);

    Ok(())
}

#[laravel::test]
async fn an_empty_cart_has_no_lines(app: Application) {
    app.get("/cart")
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("cart.lines", 0)
        .equals("cart.shipping", 0)
        .equals("cart.total", 0);
}

#[laravel::test]
async fn hidden_deleted_and_sold_out_products_drop_out(app: Application) -> laravel::Result<()> {
    let kept = create!(Product::factory().published() { stock: 2 }).await?;
    let hidden = create!(Product::factory() { stock: 5 }).await?;
    let sold_out = Product::factory().published().out_of_stock().create().await?;
    let deleted = create!(Product::factory().published() { stock: 5 }).await?;
    let cart = cart_of(&[(&kept, 4), (&hidden, 1), (&sold_out, 1), (&deleted, 1)]);
    deleted.delete().await?;

    app.get("/cart")
        .with_session(json!({ "cart": cart }))
        .await
        .assert_session_has("cart", cart_of(&[(&kept, 2)]))
        .assert_inertia()
        .has_count("cart.lines", 1)
        .equals("cart.count", 2);

    Ok(())
}

#[laravel::test]
async fn every_page_shares_the_cart_count(app: Application) -> laravel::Result<()> {
    let product = create!(Product::factory().published() { stock: 5 }).await?;

    app.get("/")
        .with_session(json!({ "cart": cart_of(&[(&product, 2)]) }))
        .await
        .assert_inertia()
        .equals("cart.count", 2);

    Ok(())
}
