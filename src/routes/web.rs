use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{admin, cart, cart_items, dashboard, home, products, registration, session};
use crate::http::middleware::ensure_admin;

pub fn routes(route: &mut Router) {
    route.get("/", home::show);
    route.get("/products", products::index);
    route.get("/products/{product}", products::show);

    route.get("/cart", cart::show);
    route.post("/cart/items/{product}", cart_items::store);
    route.put("/cart/items/{product}", cart_items::update);
    route.delete("/cart/items/{product}", cart_items::destroy);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", session::create);
        route.post("/login", session::store);
        route.get("/sign-up", registration::create);
        route.post("/sign-up", registration::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.get("/dashboard", dashboard::show);
        route.post("/logout", session::destroy);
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
        });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
