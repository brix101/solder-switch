use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::{PreventRequestForgery, Throttle};
use laravel::prelude::*;

use crate::http::handlers::{
    admin, cart, cart_discount, cart_items, checkout, connected_accounts, dashboard, email_verification, home, orders,
    password, password_resets, policies, product_reviews, products, profile, registration, session, social,
    stripe_webhooks,
};
use crate::http::middleware::ensure_admin;

pub fn routes(route: &mut Router) {
    route.get("/", home::show);
    route.get("/shipping", policies::shipping);
    route.get("/returns", policies::returns);
    route.get("/privacy", policies::privacy);
    route.get("/products", products::index);
    route.get("/products/{product}", products::show);

    route.get("/cart", cart::show);
    route.post("/cart/items/{product}", cart_items::store);
    route.put("/cart/items/{product}", cart_items::update);
    route.delete("/cart/items/{product}", cart_items::destroy);
    route.post("/cart/discount", cart_discount::store);
    route.delete("/cart/discount", cart_discount::destroy);
    route.post("/checkout", checkout::store);
    route.get("/checkout/success", checkout::show);

    // Stripe can't send a CSRF token; the handler checks Stripe's signature instead.
    route
        .post("/stripe/webhook", stripe_webhooks::store)
        .without_middleware::<PreventRequestForgery>();

    // Guests log in here; someone already logged in connects the provider to their account.
    route.get("/auth/{provider}/redirect", social::redirect);
    route.get("/auth/{provider}/callback", social::callback);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", session::create);
        route.post("/login", session::store);
        route.get("/sign-up", registration::create);
        route.post("/sign-up", registration::store);
        route.get("/forgot-password", password_resets::create);
        route.post("/forgot-password", password_resets::store);
        route.get("/reset-password/{token}", password_resets::edit);
        route.post("/reset-password", password_resets::update);
    });

    route.middleware(Authenticate).group(|route| {
        route.get("/dashboard", dashboard::show);
        route.post("/logout", session::destroy);
        route.get("/orders", orders::index);
        route.get("/orders/{order}", orders::show);
        route.post("/products/{product}/review", product_reviews::store);
        route.put("/products/{product}/review", product_reviews::update);
        route.delete("/products/{product}/review", product_reviews::destroy);
        route.get("/account", profile::edit);
        route.put("/account/profile", profile::update);
        route.put("/account/password", password::update);
        route.delete("/account/connections/{provider}", connected_accounts::destroy);
        route.get("/verify-email", email_verification::show);
        route
            .post("/verify-email", email_verification::store)
            .middleware(Throttle::per_minute(6).bucket("verification-resend"));
        route
            .get("/verify-email/{id}/{hash}", email_verification::verify)
            .middleware(Throttle::per_minute(6).bucket("verification-verify"));
    });

    route
        .prefix("/admin")
        .middleware((Authenticate, ensure_admin))
        .group(|route| {
            route.get("/", admin::dashboard::show);
            route.get("/products", admin::products::index);
            route.get("/products/create", admin::products::create);
            route.post("/products", admin::products::store);
            route.get("/products/{product}/edit", admin::products::edit);
            route.put("/products/{product}", admin::products::update);
            route.delete("/products/{product}", admin::products::destroy);
            route.post("/products/{product}/photos", admin::product_photos::store);
            route.put("/products/{product}/photos", admin::product_photos::update);
            route.delete("/products/{product}/photos/{photo}", admin::product_photos::destroy);
            route.get("/customers", admin::customers::index);
            route.get("/customers/{user}", admin::customers::show);
            route.put("/customers/{user}/admin", admin::customer_admin::update);
            route.get("/discount-codes", admin::discount_codes::index);
            route.post("/discount-codes", admin::discount_codes::store);
            route.delete("/discount-codes/{discount_code}", admin::discount_codes::destroy);
            route.get("/orders", admin::orders::index);
            route.get("/orders/{order}", admin::orders::show);
            route.put("/orders/{order}", admin::orders::update);
            route.get("/orders/{order}/emails/confirmation", admin::order_emails::confirmation);
            route.get("/orders/{order}/emails/shipped", admin::order_emails::shipped);
        });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
