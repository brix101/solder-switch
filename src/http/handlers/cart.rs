use laravel::inertia::{self, Page, props};

/// The cart's lines and total come from the shared `cart` prop.
pub async fn show() -> Page {
    inertia::render("cart/Show", props! {})
}
