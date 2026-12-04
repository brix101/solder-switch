use app::mail::OrderConfirmation;
use app::models::{Cart, Order, OrderItem, OrderStatus, Product, ShippingAddress, User};
use app::stripe;
use laravel::http::{Method, client};
use laravel::mail;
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

fn event(kind: &str, session_id: &str) -> String {
    json!({
        "id": "evt_1",
        "type": kind,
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

async fn send_signed(app: &Application, payload: &str) -> TestResponse {
    send_webhook(app, payload, &stripe::sign(payload.as_bytes(), "whsec_test")).await
}

/// A pending order for two of `product`, as checkout leaves it: the two are already out of stock.
async fn pending_order(product: &Product, session_id: &str) -> laravel::Result<Order> {
    let order = create!(Order::factory() { stripe_session_id: session_id }).await?;
    create!(OrderItem {
        order_id: order.id,
        product_id: product.id,
        name: product.name.clone(),
        price: product.price,
        quantity: 2,
    })
    .await?;
    Ok(order)
}

async fn order_for(session_id: &str) -> laravel::Result<Order> {
    Ok(Order::for_stripe_session(session_id).await?.expect("the order exists"))
}

async fn stock_of(product: &Product) -> laravel::Result<i32> {
    Ok(Product::find(product.id).await?.expect("the product exists").stock)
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
    // Two at $189, plus the $15 flat shipping rate.
    assert_eq!(order.total, 37_800 + 1_500);
    assert_eq!(order.shipping_fee, 1_500);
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
            && form["expires_at"].is_string()
            && form["line_items[0][quantity]"] == "2"
            && form["line_items[0][price_data][unit_amount]"] == "18900"
            && form["line_items[0][price_data][product_data][name]"] == "Split 42"
            // US addresses only, and the flat rate on top of the items.
            && form["shipping_address_collection[allowed_countries][0]"] == "US"
            && form["shipping_address_collection[allowed_countries][1]"].is_null()
            && form["shipping_options[0][shipping_rate_data][type]"] == "fixed_amount"
            && form["shipping_options[0][shipping_rate_data][fixed_amount][amount]"] == "1500"
            && form["shipping_options[0][shipping_rate_data][fixed_amount][currency]"] == "usd"
    });

    Ok(())
}

#[laravel::test]
async fn checkout_sets_the_stock_aside(app: Application) -> laravel::Result<()> {
    let _http = fake_stripe();
    let product = create!(Product::factory().published() { stock: 5 }).await?;

    app.post("/checkout")
        .with_session(json!({ "cart": cart_of(&[(&product, 2)]) }))
        .await
        .assert_redirect_to(STRIPE_PAGE);

    assert_eq!(stock_of(&product).await?, 3);

    Ok(())
}

#[laravel::test]
async fn the_last_one_goes_to_the_first_checkout(app: Application) -> laravel::Result<()> {
    let http = fake_stripe();
    let product = create!(Product::factory().published() { name: "Split 42", stock: 1 }).await?;
    let cart = json!({ "cart": cart_of(&[(&product, 1)]) });

    app.post("/checkout")
        .with_session(&cart)
        .await
        .assert_redirect_to(STRIPE_PAGE);
    app.post("/checkout")
        .with_session(&cart)
        .await
        .assert_redirect_to("/cart");

    assert_eq!(Order::query().count().await?, 1);
    assert_eq!(stock_of(&product).await?, 0);
    http.assert_sent_count(1);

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
async fn the_paid_webhook_marks_the_order_paid(app: Application) -> laravel::Result<()> {
    let product = create!(Product::factory().published() { stock: 3 }).await?;
    pending_order(&product, "cs_test_paid").await?;

    send_signed(&app, &event("checkout.session.completed", "cs_test_paid"))
        .await
        .assert_ok();

    let order = order_for("cs_test_paid").await?;
    assert_eq!(order.status, OrderStatus::Paid);
    assert_eq!(order.email.as_deref(), Some("ada@example.com"));
    assert!(order.paid_at.is_some());
    assert_eq!(
        stock_of(&product).await?,
        3,
        "the stock was already set aside at checkout"
    );

    Ok(())
}

#[laravel::test]
async fn a_repeated_paid_webhook_changes_nothing(app: Application) -> laravel::Result<()> {
    let product = create!(Product::factory().published() { stock: 3 }).await?;
    pending_order(&product, "cs_test_twice").await?;
    let payload = event("checkout.session.completed", "cs_test_twice");

    send_signed(&app, &payload).await.assert_ok();
    let first = order_for("cs_test_twice").await?;
    send_signed(&app, &payload).await.assert_ok();
    let second = order_for("cs_test_twice").await?;

    assert_eq!(second.status, OrderStatus::Paid);
    assert_eq!(second.paid_at, first.paid_at);

    Ok(())
}

#[laravel::test]
async fn an_expired_checkout_puts_the_stock_back_once(app: Application) -> laravel::Result<()> {
    let product = create!(Product::factory().published() { stock: 3 }).await?;
    pending_order(&product, "cs_test_expired").await?;
    let payload = event("checkout.session.expired", "cs_test_expired");

    send_signed(&app, &payload).await.assert_ok();
    send_signed(&app, &payload).await.assert_ok();

    assert_eq!(order_for("cs_test_expired").await?.status, OrderStatus::Cancelled);
    assert_eq!(stock_of(&product).await?, 5);

    Ok(())
}

#[laravel::test]
async fn an_expired_event_leaves_a_paid_order_alone(app: Application) -> laravel::Result<()> {
    let product = create!(Product::factory().published() { stock: 3 }).await?;
    pending_order(&product, "cs_test_late").await?;

    send_signed(&app, &event("checkout.session.completed", "cs_test_late"))
        .await
        .assert_ok();
    send_signed(&app, &event("checkout.session.expired", "cs_test_late"))
        .await
        .assert_ok();

    assert_eq!(order_for("cs_test_late").await?.status, OrderStatus::Paid);
    assert_eq!(stock_of(&product).await?, 3);

    Ok(())
}

#[laravel::test]
async fn a_webhook_with_a_bad_signature_is_rejected(app: Application) -> laravel::Result<()> {
    create!(Order::factory() { stripe_session_id: "cs_test_forged" }).await?;

    let payload = event("checkout.session.completed", "cs_test_forged");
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

    send_signed(&app, &payload).await.assert_ok();
}

fn paid_with_address(session_id: &str, at: &str) -> String {
    let address = json!({
        "name": "Ada Lovelace",
        "address": {
            "line1": "12 Analytical Way",
            "line2": "",
            "city": "Portland",
            "state": "OR",
            "postal_code": "97201",
            "country": "US",
        },
    });
    let mut object = json!({
        "id": session_id,
        "payment_status": "paid",
        "customer_details": { "email": "ada@example.com" },
    });
    // Newer API versions send `collected_information.shipping_details`; older ones `shipping_details`.
    if at == "collected_information" {
        object["collected_information"] = json!({ "shipping_details": address });
    } else {
        object["shipping_details"] = address;
    }
    json!({ "id": "evt_1", "type": "checkout.session.completed", "data": { "object": object } }).to_string()
}

#[laravel::test]
async fn the_paid_webhook_saves_the_shipping_address(app: Application) -> laravel::Result<()> {
    let product = create!(Product::factory().published() { stock: 3 }).await?;

    for (session_id, at) in [
        ("cs_test_new", "collected_information"),
        ("cs_test_old", "shipping_details"),
    ] {
        pending_order(&product, session_id).await?;
        send_signed(&app, &paid_with_address(session_id, at)).await.assert_ok();

        let address = order_for(session_id)
            .await?
            .shipping_address
            .expect("the address was saved");
        assert_eq!(
            address,
            ShippingAddress {
                name: "Ada Lovelace".into(),
                line1: "12 Analytical Way".into(),
                // An empty second line is no line.
                line2: None,
                city: "Portland".into(),
                state: "OR".into(),
                postal_code: "97201".into(),
                country: "US".into(),
            }
        );
    }

    Ok(())
}

#[laravel::test]
async fn the_confirmation_email_shows_shipping_and_the_address(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    create!(Order::factory() { stripe_session_id: "cs_test_mail", shipping_fee: 1_500 }).await?;
    send_signed(&app, &paid_with_address("cs_test_mail", "collected_information"))
        .await
        .assert_ok();
    let order = order_for("cs_test_mail").await?;

    let email = OrderConfirmation::new(&order, &order.items().await?);
    assert_eq!(email.shipping, "$15.00");
    assert_eq!(
        email.address,
        ["Ada Lovelace", "12 Analytical Way", "Portland, OR 97201", "US"]
    );
    mail.assert_queued_where::<OrderConfirmation>(|queued| {
        queued.text().is_some_and(|text| {
            text.contains("Shipping") && text.contains("$15.00") && text.contains("12 Analytical Way")
        })
    });

    Ok(())
}
