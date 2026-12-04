use app::console::low_stock::send_low_stock_alert;
use app::mail::LowStockAlert;
use app::models::{Product, User};
use laravel::mail;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn admins_get_the_keyboards_running_low(_app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let admin = User::factory().admin().create().await?;
    User::factory().create().await?;
    create!(Product::factory().published() { name: "Split 42", stock: 3 }).await?;
    create!(Product::factory().published() { name: "Alpha 60", stock: 0 }).await?;
    create!(Product::factory().published() { name: "Plenty", stock: 4 }).await?;
    // Hidden from the shop, so it isn't selling anyway.
    create!(Product::factory() { name: "Prototype", stock: 0, published: false }).await?;

    assert_eq!(send_low_stock_alert().await?, 2);

    mail.assert_queued_times::<LowStockAlert>(1);
    mail.assert_queued_where::<LowStockAlert>(|queued| {
        let names: Vec<&str> = queued
            .mailable()
            .products
            .iter()
            .map(|line| line.name.as_str())
            .collect();
        queued.has_to(admin.email.as_str())
            && queued.subject() == "Low stock: 2 keyboards"
            // Sold out first.
            && names == ["Alpha 60", "Split 42"]
            && queued
                .text()
                .is_some_and(|text| text.contains("Sold out") && text.contains("/admin/products/"))
    });

    Ok(())
}

#[laravel::test]
async fn every_admin_gets_a_copy(_app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    User::factory().admin().count(2).create().await?;
    create!(Product::factory().published() { stock: 1 }).await?;

    send_low_stock_alert().await?;

    mail.assert_queued_times::<LowStockAlert>(2);

    Ok(())
}

#[laravel::test]
async fn nothing_is_sent_when_stock_is_fine(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    User::factory().admin().create().await?;
    create!(Product::factory().published() { stock: 10 }).await?;

    app.command("stock:alert")
        .await
        .assert_successful()
        .assert_error_output_contains("No email sent");

    mail.assert_nothing_sent();

    Ok(())
}

#[laravel::test]
async fn the_command_says_how_many_are_low(app: Application) -> laravel::Result<()> {
    let _mail = mail::fake();
    User::factory().admin().create().await?;
    create!(Product::factory().published() { stock: 2 }).await?;

    app.command("stock:alert")
        .await
        .assert_successful()
        .assert_error_output_contains("about 1 keyboard running low");

    Ok(())
}
