use app::mail::OrderConfirmation;
use app::models::{Cart, DiscountCode, DiscountKind, Order, Product, User};
use laravel::http::{Method, client};
use laravel::model::create;
use laravel::testing::prelude::*;

const STRIPE_PAGE: &str = "https://checkout.stripe.com/c/pay/cs_test_123";

fn cart_of(product: &Product, quantity: u32) -> Cart {
    let mut cart = Cart::default();
    cart.add(product.id, quantity, u32::MAX);
    cart
}

fn fake_stripe() -> client::HttpFake {
    client::fake()
        .with("api.stripe.com/v1/coupons", json!({ "id": "coupon_123" }))
        .with(
            "api.stripe.com/v1/checkout/sessions",
            json!({ "id": "cs_test_123", "url": STRIPE_PAGE }),
        )
        .prevent_stray_requests()
}

#[laravel::test]
async fn customers_can_apply_a_code_in_any_case(app: Application) -> laravel::Result<()> {
    let product = create!(Product::factory().published() { price: 20_000, stock: 5 }).await?;
    DiscountCode::factory()
        .percent(10)
        .state(|code, _| code.code("SPRING-10"))
        .create()
        .await?;

    app.post("/cart/discount")
        .with_session(json!({ "cart": cart_of(&product, 1) }))
        .from("/cart")
        .form([("code", " spring-10 ")])
        .await
        .assert_redirect_back_without_errors()
        .assert_session_has("discount_code", "SPRING-10");

    app.get("/cart")
        .with_session(json!({ "cart": cart_of(&product, 1), "discount_code": "SPRING-10" }))
        .await
        .assert_inertia()
        .equals("cart.subtotal", 20_000)
        .equals("cart.discount.code", "SPRING-10")
        .equals("cart.discount.label", "10% off")
        .equals("cart.discount.amount", 2_000)
        .equals("cart.total", 18_000 + 1_500);

    Ok(())
}

#[laravel::test]
async fn unknown_and_expired_codes_are_refused(app: Application) -> laravel::Result<()> {
    let yesterday = laravel::now().minus(1.day()).date();
    create!(DiscountCode::factory() { code: "OLD", expires_on: yesterday }).await?;

    for code in ["NOPE", "OLD"] {
        app.post("/cart/discount")
            .from("/cart")
            .form([("code", code)])
            .await
            .assert_redirect_back_with_errors(&["code"])
            .assert_session_missing("discount_code");
    }

    Ok(())
}

#[laravel::test]
async fn a_code_works_through_its_last_day(app: Application) -> laravel::Result<()> {
    create!(DiscountCode::factory() { code: "TODAY", expires_on: laravel::now().date() }).await?;

    app.post("/cart/discount")
        .from("/cart")
        .form([("code", "TODAY")])
        .await
        .assert_redirect_back_without_errors();

    Ok(())
}

#[laravel::test]
async fn customers_can_remove_the_code(app: Application) {
    app.delete("/cart/discount")
        .with_session(json!({ "discount_code": "SPRING-10" }))
        .from("/cart")
        .await
        .assert_redirect_back()
        .assert_session_missing("discount_code");
}

#[laravel::test]
async fn a_deleted_code_drops_out_of_the_cart(app: Application) -> laravel::Result<()> {
    let product = create!(Product::factory().published() { price: 20_000, stock: 5 }).await?;

    app.get("/cart")
        .with_session(json!({ "cart": cart_of(&product, 1), "discount_code": "GONE" }))
        .await
        .assert_session_missing("discount_code")
        .assert_inertia()
        .equals("cart.discount", serde_json::Value::Null)
        .equals("cart.total", 20_000 + 1_500);

    Ok(())
}

#[laravel::test]
async fn checkout_charges_the_discounted_total_on_stripe(app: Application) -> laravel::Result<()> {
    let http = fake_stripe();
    let product = create!(Product::factory().published() { price: 18_900, stock: 5 }).await?;
    DiscountCode::factory()
        .fixed(1_500)
        .state(|code, _| code.code("TAKE-15"))
        .create()
        .await?;

    app.post("/checkout")
        .with_session(json!({ "cart": cart_of(&product, 2), "discount_code": "TAKE-15" }))
        .await
        .assert_redirect_to(STRIPE_PAGE);

    let order = Order::for_stripe_session("cs_test_123")
        .await?
        .expect("the order exists");
    assert_eq!(order.total, 37_800 - 1_500 + 1_500);
    assert_eq!(order.discount, 1_500);
    assert_eq!(order.discount_code.as_deref(), Some("TAKE-15"));

    http.assert_sent(|request| {
        let form = request.data();
        request.method() == Method::POST
            && request.url().ends_with("/v1/coupons")
            && form["amount_off"] == "1500"
            && form["currency"] == "usd"
            && form["max_redemptions"] == "1"
    });
    http.assert_sent(|request| {
        request.url().ends_with("/v1/checkout/sessions") && request.data()["discounts[0][coupon]"] == "coupon_123"
    });

    Ok(())
}

#[laravel::test]
async fn checkout_without_a_code_creates_no_coupon(app: Application) -> laravel::Result<()> {
    let http = fake_stripe();
    let product = create!(Product::factory().published() { stock: 5 }).await?;

    app.post("/checkout")
        .with_session(json!({ "cart": cart_of(&product, 1) }))
        .await
        .assert_redirect_to(STRIPE_PAGE);

    http.assert_sent_count(1);
    assert_eq!(
        Order::for_stripe_session("cs_test_123")
            .await?
            .expect("the order exists")
            .discount,
        0
    );

    Ok(())
}

#[laravel::test]
async fn the_confirmation_email_shows_the_discount(_app: Application) -> laravel::Result<()> {
    let order = create!(Order::factory() { total: 36_300, discount_code: "TAKE-15", discount: 1_500 }).await?;

    assert_eq!(
        OrderConfirmation::new(&order, &[]).discount.as_deref(),
        Some("TAKE-15: −$15.00")
    );

    Ok(())
}

#[laravel::test]
async fn admins_can_add_percent_and_fixed_codes(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.post("/admin/discount-codes")
        .acting_as(&admin)
        .form([("code", "spring-10"), ("kind", "percent"), ("value", "10")])
        .await
        .assert_redirect_to("/admin/discount-codes");
    app.post("/admin/discount-codes")
        .acting_as(&admin)
        .form([("code", "TAKE-15"), ("kind", "fixed"), ("value", "1500")])
        .await
        .assert_redirect_to("/admin/discount-codes");

    let spring = DiscountCode::find_usable("SPRING-10")
        .await?
        .expect("the code was saved");
    assert_eq!((spring.kind, spring.value), (DiscountKind::Percent, 10));
    let take = DiscountCode::find_usable("TAKE-15").await?.expect("the code was saved");
    assert_eq!((take.kind, take.value), (DiscountKind::Fixed, 1_500));

    app.get("/admin/discount-codes")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("admin/discount-codes/Index")
        .has_count("codes", 2);

    Ok(())
}

#[laravel::test]
async fn codes_must_be_valid(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    DiscountCode::factory()
        .state(|code, _| code.code("TAKEN"))
        .create()
        .await?;

    for (fields, error) in [
        ([("code", "TAKEN"), ("kind", "percent"), ("value", "10")], "code"),
        ([("code", "with space"), ("kind", "percent"), ("value", "10")], "code"),
        ([("code", "TOO-MUCH"), ("kind", "percent"), ("value", "101")], "value"),
        ([("code", "ZERO"), ("kind", "fixed"), ("value", "0")], "value"),
    ] {
        app.post("/admin/discount-codes")
            .acting_as(&admin)
            .from("/admin/discount-codes")
            .form(fields)
            .await
            .assert_redirect_back_with_errors(&[error]);
    }

    assert_eq!(DiscountCode::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn admins_can_delete_a_code(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let code = DiscountCode::factory().create().await?;

    app.delete(format!("/admin/discount-codes/{}", code.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/discount-codes");

    assert_eq!(DiscountCode::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn regular_users_cannot_manage_codes(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/admin/discount-codes")
        .acting_as(&user)
        .await
        .assert_forbidden();
    app.post("/admin/discount-codes")
        .acting_as(&user)
        .form([("code", "FREE"), ("kind", "percent"), ("value", "100")])
        .await
        .assert_forbidden();

    Ok(())
}
