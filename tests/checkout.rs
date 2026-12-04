use app::models::{Cart, Order, OrderStatus, Product, User};
use app::stripe;
use laravel::http::{Method, client};
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

const STRIPE_PAGE: &str = "https://checkout.stripe.com/c/pay/cs_test_123";

fn cart_of(items: &[(&Product, u32)]) -> Cart {
    let mut cart = Cart::default();
    for (product, quantity) in items {
        cart.add(product.id, *quantity, u32::MAX);
    }
    cart
}

fn fake_stripe() -> client::HttpFake {
    client::fake()
        .with(
            "api.stripe.com/v1/checkout/sessions",
            json!({ "id": "cs_test_123", "url": STRIPE_PAGE }),
        )
        .prevent_stray_requests()
}

fn completed_event(session_id: &str) -> String {
    json!({
        "id": "evt_1",
        "type": "checkout.session.completed",
        "data": { "object": {
            "id": session_id,
            "payment_status": "paid",
            "customer_details": { "email": "ada@example.com" },
        } },
    })
    .to_string()
}

async fn send_webhook(app: &Application, payload: &str, signature: &str) -> TestResponse {
    app.post("/stripe/webhook")
        .header("content-type", "application/json")
        .header("stripe-signature", signature)
        .body(payload.to_owned())
        .await
}

async fn order_for(session_id: &str) -> laravel::Result<Order> {
    Ok(Order::query()
        .filter(Order::stripe_session_id.eq(session_id))
        .first()
        .await?
        .expect("the order exists"))
}

#[laravel::test]
async fn checkout_saves_a_pending_order_and_sends_the_customer_to_stripe(app: Application) -> laravel::Result<()> {
    let http = fake_stripe();
    let split = create!(Product::factory().published() { name: "Split 42", price: 18_900, stock: 5 }).await?;
    let user = User::factory().create().await?;

    app.post("/checkout")
        .acting_as(&user)
        .with_session(json!({ "cart": cart_of(&[(&split, 2)]) }))
        .await
        .assert_redirect_to(STRIPE_PAGE);

    let order = order_for("cs_test_123").await?;
    assert_eq!(order.status, OrderStatus::Pending);
    assert_eq!(order.total, 37_800);
    assert_eq!(order.user_id, Some(user.id));

    let items = order.items().await?;
    assert_eq!(items.len(), 1);
    assert_eq!(
        (items[0].name.as_str(), items[0].price, items[0].quantity),
        ("Split 42", 18_900, 2)
    );

    let order_id = order.id.to_string();
    http.assert_sent(|request| {
        let form = request.data();
        request.method() == Method::POST
            && form["mode"] == "payment"
            && form["client_reference_id"] == order_id.as_str()
            && form["customer_email"] == user.email.as_str()
            && form["line_items[0][quantity]"] == "2"
            && form["line_items[0][price_data][unit_amount]"] == "18900"
            && form["line_items[0][price_data][product_data][name]"] == "Split 42"
    });

    Ok(())
}

#[laravel::test]
async fn guests_can_check_out(app: Application) -> laravel::Result<()> {
    let _http = fake_stripe();
    let product = create!(Product::factory().published() { stock: 5 }).await?;

    app.post("/checkout")
        .with_session(json!({ "cart": cart_of(&[(&product, 1)]) }))
        .await
        .assert_redirect_to(STRIPE_PAGE);

    assert_eq!(order_for("cs_test_123").await?.user_id, None);

    Ok(())
}

#[laravel::test]
async fn an_empty_cart_cannot_check_out(app: Application) -> laravel::Result<()> {
    let http = fake_stripe();

    app.post("/checkout").await.assert_redirect_to("/cart");

    http.assert_nothing_sent();
    assert_eq!(Order::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn the_success_page_shows_the_order_and_empties_the_cart(app: Application) -> laravel::Result<()> {
    let product = create!(Product::factory().published() { stock: 5 }).await?;
    let order = Order::factory().create().await?;

    app.get("/checkout/success")
        .with_session(json!({ "cart": cart_of(&[(&product, 1)]), "checkout_order": order.id }))
        .await
        .assert_ok()
        .assert_session_missing("cart")
        .assert_inertia()
        .component("checkout/Success")
        .equals("order.id", order.id)
        .equals("order.status", "pending");

    Ok(())
}

#[laravel::test]
async fn the_success_page_needs_a_checkout_from_this_browser(app: Application) {
    app.get("/checkout/success").await.assert_redirect_to("/");
}

#[laravel::test]
async fn the_webhook_marks_the_order_paid_and_takes_stock(app: Application) -> laravel::Result<()> {
    let product = create!(Product::factory().published() { stock: 5 }).await?;
    let order = create!(Order::factory() { stripe_session_id: "cs_test_paid" }).await?;
    create!(app::models::OrderItem {
        order_id: order.id,
        product_id: product.id,
        name: product.name.clone(),
        price: product.price,
        quantity: 2,
    })
    .await?;

    let payload = completed_event("cs_test_paid");
    send_webhook(&app, &payload, &stripe::sign(payload.as_bytes(), "whsec_test"))
        .await
        .assert_ok();

    let order = order_for("cs_test_paid").await?;
    assert_eq!(order.status, OrderStatus::Paid);
    assert_eq!(order.email.as_deref(), Some("ada@example.com"));
    assert!(order.paid_at.is_some());
    assert_eq!(Product::find(product.id).await?.expect("the product exists").stock, 3);

    Ok(())
}

#[laravel::test]
async fn a_repeated_webhook_takes_stock_only_once(app: Application) -> laravel::Result<()> {
    let product = create!(Product::factory().published() { stock: 5 }).await?;
    let order = create!(Order::factory() { stripe_session_id: "cs_test_twice" }).await?;
    create!(app::models::OrderItem {
        order_id: order.id,
        product_id: product.id,
        name: product.name.clone(),
        price: product.price,
        quantity: 2,
    })
    .await?;

    let payload = completed_event("cs_test_twice");
    let signature = stripe::sign(payload.as_bytes(), "whsec_test");
    send_webhook(&app, &payload, &signature).await.assert_ok();
    send_webhook(&app, &payload, &signature).await.assert_ok();

    assert_eq!(Product::find(product.id).await?.expect("the product exists").stock, 3);

    Ok(())
}

#[laravel::test]
async fn a_webhook_with_a_bad_signature_is_rejected(app: Application) -> laravel::Result<()> {
    create!(Order::factory() { stripe_session_id: "cs_test_forged" }).await?;

    let payload = completed_event("cs_test_forged");
    send_webhook(&app, &payload, &stripe::sign(payload.as_bytes(), "whsec_wrong"))
        .await
        .assert_status(400);
    send_webhook(&app, &payload, "").await.assert_status(400);

    assert_eq!(order_for("cs_test_forged").await?.status, OrderStatus::Pending);

    Ok(())
}

#[laravel::test]
async fn other_webhook_events_are_ignored(app: Application) {
    let payload = json!({ "type": "invoice.paid", "data": { "object": {} } }).to_string();

    send_webhook(&app, &payload, &stripe::sign(payload.as_bytes(), "whsec_test"))
        .await
        .assert_ok();
}
