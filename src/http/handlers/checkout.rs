use laravel::auth::Auth;
use laravel::http::Response;
use laravel::inertia::{self, props};
use laravel::model::update;
use laravel::prelude::*;

use crate::models::{Cart, CartSummary, Order, User};
use crate::stripe;

/// The order this browser is checking out, so the success page shows only its own order.
const SESSION_KEY: &str = "checkout_order";

/// Saves a pending order from the cart and sends the customer to Stripe's payment page.
pub async fn store(session: Session, auth: Auth<User>) -> laravel::Result<Response> {
    let cart = CartSummary::load(&session).await?;
    if cart.lines.is_empty() {
        return Ok(Redirect::to("/cart").into_response());
    }

    let user = auth.user().await?;
    let (mut order, items) = match Order::place(&cart, user.as_ref().map(|user| user.id)).await? {
        Ok(placed) => placed,
        Err(out_of_stock) => {
            inertia::flash("error", out_of_stock.to_string())?;
            return Ok(Redirect::to("/cart").into_response());
        }
    };

    let checkout =
        stripe::create_checkout_session(&order, &items, user.as_ref().map(|user| user.email.as_str())).await?;
    update!(order {
        stripe_session_id: checkout.id.clone()
    })
    .await?;
    session.put(SESSION_KEY, order.id);

    Ok(inertia::location(checkout.url.or_abort(502)?)?.into_response())
}

/// Where Stripe sends the customer after paying. The order turns paid when the webhook arrives,
/// which may be a moment after this page first loads.
pub async fn show(session: Session) -> laravel::Result<Response> {
    let Some(order_id) = session.get::<i64>(SESSION_KEY) else {
        return Ok(Redirect::to("/").into_response());
    };
    let order = Order::find(order_id).await?.or_abort(404)?;
    let items = order.items().await?;

    Cart::clear(&session);

    Ok(inertia::render("checkout/Success", props! { order, items }).into_response())
}
