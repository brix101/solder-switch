use laravel::config::Section;
use laravel::prelude::*;

use crate::config::services::StripeConfig;
use crate::mail::OrderConfirmation;
use crate::models::Order;
use crate::stripe::{self, StripeEvent};

/// Receives Stripe's events. Nothing here is trusted until the signature checks out, because
/// anyone can POST to this URL.
pub async fn store(config: Section<StripeConfig>, request: Request) -> laravel::Result<&'static str> {
    let payload = request.content().or_abort(400)?;
    let signature = request.header("stripe-signature").or_abort(400)?;

    if let Err(error) = stripe::verify_signature(payload, signature, &config.webhook_secret) {
        tracing::warn!(%error, "rejected a Stripe webhook");
        return Err(laravel::abort(400));
    }

    match StripeEvent::parse(payload).ok().or_abort(400)? {
        StripeEvent::CheckoutCompleted(session) if session.payment_status == "paid" => {
            let email = session.customer_details.and_then(|details| details.email);
            if Order::mark_paid(&session.id, email).await?
                && let Some(order) = Order::for_stripe_session(&session.id).await?
            {
                let order = order.link_to_verified_account().await?;
                OrderConfirmation::queue_for(&order).await?;
            }
        }
        StripeEvent::CheckoutExpired(session) => {
            Order::expire(&session.id).await?;
        }
        _ => {}
    }

    Ok("ok")
}
