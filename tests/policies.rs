use laravel::testing::prelude::*;

#[laravel::test]
async fn the_shipping_page_shows_the_rate_checkout_charges(app: Application) {
    app.get("/shipping")
        .await
        .assert_ok()
        .assert_inertia()
        .component("policies/Shipping")
        .equals("rate", 1_500)
        .satisfies("contactEmail", |email: String| email.contains('@'));
}

#[laravel::test]
async fn the_returns_and_privacy_pages_render(app: Application) {
    app.get("/returns")
        .await
        .assert_inertia()
        .component("policies/Returns")
        .satisfies("contactEmail", |email: String| email.contains('@'));

    app.get("/privacy")
        .await
        .assert_inertia()
        .component("policies/Privacy")
        .satisfies("contactEmail", |email: String| email.contains('@'));
}
