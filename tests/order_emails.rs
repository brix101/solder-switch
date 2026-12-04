use app::mail::{OrderConfirmation, OrderShipped};
use app::models::{Order, OrderItem, OrderStatus, User};
use app::stripe;
use laravel::mail;
use laravel::model::create;
use laravel::testing::prelude::*;

async fn order_with_item(order: Order) -> laravel::Result<Order> {
    create!(OrderItem {
        order_id: order.id,
        name: "Split 42",
        price: 18_900,
        quantity: 2,
    })
    .await?;
    Ok(order)
}

async fn pay(app: &Application, session_id: &str) {
    let payload = json!({
        "type": "checkout.session.completed",
        "data": { "object": {
            "id": session_id,
            "payment_status": "paid",
            "customer_details": { "email": "ada@example.com" },
        } },
    })
    .to_string();

    app.post("/stripe/webhook")
        .header("content-type", "application/json")
        .header("stripe-signature", stripe::sign(payload.as_bytes(), "whsec_test"))
        .body(payload)
        .await
        .assert_ok();
}

#[laravel::test]
async fn paying_queues_the_order_confirmation(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let order =
        order_with_item(create!(Order::factory() { stripe_session_id: "cs_test_1", total: 37_800 }).await?).await?;

    pay(&app, "cs_test_1").await;

    mail.assert_queued_where::<OrderConfirmation>(|queued| {
        queued.has_to("ada@example.com")
            && queued.subject() == format!("Order #{} is confirmed", order.id)
            && queued.mailable().total == "$378.00"
            && queued
                .text()
                .is_some_and(|text| text.contains("Split 42") && text.contains("$378.00"))
    });

    Ok(())
}

#[laravel::test]
async fn a_repeated_webhook_sends_one_confirmation(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    order_with_item(create!(Order::factory() { stripe_session_id: "cs_test_2" }).await?).await?;

    pay(&app, "cs_test_2").await;
    pay(&app, "cs_test_2").await;

    mail.assert_queued_times::<OrderConfirmation>(1);

    Ok(())
}

#[laravel::test]
async fn logged_in_customers_get_a_link_to_their_order(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let guest = Order::factory().create().await?;
    let member = create!(Order::factory() { user_id: user.id }).await?;

    assert_eq!(OrderConfirmation::new(&guest, &[]).url, None);
    assert!(
        OrderConfirmation::new(&member, &[])
            .url
            .is_some_and(|url| url.ends_with(&format!("/orders/{}", member.id)))
    );

    Ok(())
}

#[laravel::test]
async fn shipping_queues_the_tracking_email(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let admin = User::factory().admin().create().await?;
    let order = create!(Order::factory().status(OrderStatus::Paid) { email: "ada@example.com" }).await?;

    app.put(format!("/admin/orders/{}", order.id))
        .acting_as(&admin)
        .form([("status", "shipped"), ("tracking_number", "1Z999AA10123456784")])
        .await
        .assert_redirect();

    mail.assert_queued_where::<OrderShipped>(|queued| {
        queued.has_to("ada@example.com")
            && queued.mailable().order_id == order.id
            && queued.text().is_some_and(|text| text.contains("1Z999AA10123456784"))
    });

    Ok(())
}

#[laravel::test]
async fn other_status_changes_send_nothing(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let admin = User::factory().admin().create().await?;
    let order = create!(Order::factory().status(OrderStatus::Paid) { email: "ada@example.com" }).await?;

    app.put(format!("/admin/orders/{}", order.id))
        .acting_as(&admin)
        .form([("status", "cancelled")])
        .await
        .assert_redirect();

    mail.assert_nothing_sent();

    Ok(())
}

#[laravel::test]
async fn admins_can_preview_the_emails(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let user = User::factory().create().await?;
    let paid = order_with_item(Order::factory().status(OrderStatus::Paid).create().await?).await?;
    let shipped = create!(Order::factory().status(OrderStatus::Shipped) { tracking_number: "1Z999" }).await?;

    app.get(format!("/admin/orders/{}/emails/confirmation", paid.id))
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see("Thanks for your order!")
        .assert_see("Split 42");
    app.get(format!("/admin/orders/{}/emails/shipped", shipped.id))
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see("1Z999");
    app.get(format!("/admin/orders/{}/emails/shipped", paid.id))
        .acting_as(&admin)
        .await
        .assert_not_found();
    app.get(format!("/admin/orders/{}/emails/confirmation", paid.id))
        .acting_as(&user)
        .await
        .assert_forbidden();

    Ok(())
}
