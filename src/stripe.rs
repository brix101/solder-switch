//! The slice of Stripe's API the shop uses: Checkout sessions and webhook events.

use std::time::{SystemTime, UNIX_EPOCH};

use hmac::{Hmac, KeyInit, Mac};
use laravel::http::client;
use laravel::url;
use serde::Deserialize;
use sha2::Sha256;

use crate::config::services::StripeConfig;
use crate::models::{Order, OrderItem, ShippingAddress};

const API: &str = "https://api.stripe.com/v1";

/// Older signed webhooks are rejected, so a captured request can't be replayed later.
const TOLERANCE_SECONDS: i64 = 300;

/// How long a customer has to pay before the session expires and the stock goes back on sale.
const CHECKOUT_MINUTES: i64 = 31;

/// Where the shop ships: Stripe's page only accepts addresses in these countries.
const SHIPS_TO: [&str; 1] = ["US"];

#[derive(Debug, Deserialize)]
pub struct CheckoutSession {
    pub id: String,
    /// Stripe's hosted payment page. Only set while the session is open.
    pub url: Option<String>,
    #[serde(default)]
    pub payment_status: String,
    pub customer_details: Option<CustomerDetails>,
    /// Where Stripe's newer API versions put the shipping address.
    pub collected_information: Option<CollectedInformation>,
    /// Where older API versions put it.
    pub shipping_details: Option<ShippingDetails>,
}

#[derive(Debug, Deserialize)]
pub struct CustomerDetails {
    pub email: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CollectedInformation {
    pub shipping_details: Option<ShippingDetails>,
}

#[derive(Debug, Deserialize)]
pub struct ShippingDetails {
    pub name: Option<String>,
    pub address: Option<StripeAddress>,
}

#[derive(Debug, Deserialize)]
pub struct StripeAddress {
    pub line1: Option<String>,
    pub line2: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub postal_code: Option<String>,
    pub country: Option<String>,
}

impl CheckoutSession {
    pub fn email(&self) -> Option<String> {
        self.customer_details.as_ref()?.email.clone()
    }

    /// The address the customer entered on Stripe's page, whichever API version sent it.
    pub fn shipping_address(&self) -> Option<ShippingAddress> {
        let details = self
            .collected_information
            .as_ref()
            .and_then(|collected| collected.shipping_details.as_ref())
            .or(self.shipping_details.as_ref())?;
        let address = details.address.as_ref()?;
        let text = |value: &Option<String>| value.clone().unwrap_or_default();

        Some(ShippingAddress {
            name: text(&details.name),
            line1: text(&address.line1),
            line2: address.line2.clone().filter(|line| !line.is_empty()),
            city: text(&address.city),
            state: text(&address.state),
            postal_code: text(&address.postal_code),
            country: text(&address.country),
        })
    }
}

fn config() -> StripeConfig {
    laravel::config().section::<StripeConfig>().clone()
}

/// Creates a Checkout session that charges for the order's items.
pub async fn create_checkout_session(
    order: &Order,
    items: &[OrderItem],
    customer_email: Option<&str>,
) -> laravel::Result<CheckoutSession> {
    let mut form = vec![
        ("mode".to_owned(), "payment".to_owned()),
        ("client_reference_id".to_owned(), order.id.to_string()),
        ("success_url".to_owned(), url::to("/checkout/success")),
        // Cancelling on Stripe's page brings the customer back to their cart, untouched.
        ("cancel_url".to_owned(), url::to("/cart")),
        // The order holds its stock until then; Stripe's minimum is 30 minutes.
        (
            "expires_at".to_owned(),
            (unix_now() + CHECKOUT_MINUTES * 60).to_string(),
        ),
    ];

    if let Some(email) = customer_email {
        form.push(("customer_email".to_owned(), email.to_owned()));
    }

    // Stripe's form encoding for nested lists: line_items[0][price_data][currency]=usd
    for (index, item) in items.iter().enumerate() {
        let field = |name: &str| format!("line_items[{index}]{name}");
        form.extend([
            (field("[quantity]"), item.quantity.to_string()),
            (field("[price_data][currency]"), "usd".to_owned()),
            (field("[price_data][unit_amount]"), item.price.to_string()),
            (field("[price_data][product_data][name]"), item.name.clone()),
        ]);
    }

    // Stripe asks for the address and charges the order's shipping fee on top of the items.
    for (index, country) in SHIPS_TO.iter().enumerate() {
        form.push((
            format!("shipping_address_collection[allowed_countries][{index}]"),
            (*country).to_owned(),
        ));
    }
    let rate = |name: &str| format!("shipping_options[0][shipping_rate_data]{name}");
    form.extend([
        (rate("[type]"), "fixed_amount".to_owned()),
        (
            rate("[display_name]"),
            if order.shipping_fee > 0 {
                "Standard shipping"
            } else {
                "Free shipping"
            }
            .to_owned(),
        ),
        (rate("[fixed_amount][amount]"), order.shipping_fee.to_string()),
        (rate("[fixed_amount][currency]"), "usd".to_owned()),
    ]);

    if order.discount > 0 {
        let coupon = create_coupon(order).await?;
        form.push(("discounts[0][coupon]".to_owned(), coupon.id));
    }

    let session = client::post(format!("{API}/checkout/sessions"))
        .basic_auth(&config().secret, "")
        // Retrying the same order can't create a second session.
        .header("idempotency-key", format!("order-{}", order.id))
        .form(form)
        .ensure_successful()
        .await?
        .json()?;

    Ok(session)
}

#[derive(Debug, Deserialize)]
pub struct Coupon {
    pub id: String,
}

/// A one-off coupon for exactly the order's discount, so Stripe charges the same total as the
/// order. The shop's own `discount_codes` decide what a code is worth; Stripe only applies it.
async fn create_coupon(order: &Order) -> laravel::Result<Coupon> {
    let code = order.discount_code.clone().unwrap_or_default();
    let coupon = client::post(format!("{API}/coupons"))
        .basic_auth(&config().secret, "")
        .header("idempotency-key", format!("order-{}-coupon", order.id))
        .form(vec![
            ("amount_off".to_owned(), order.discount.to_string()),
            ("currency".to_owned(), "usd".to_owned()),
            ("duration".to_owned(), "once".to_owned()),
            ("max_redemptions".to_owned(), "1".to_owned()),
            // Shown on Stripe's payment page next to the discount.
            ("name".to_owned(), code),
        ])
        .ensure_successful()
        .await?
        .json()?;

    Ok(coupon)
}

/// The webhook events the shop acts on. Everything else is `Other` and ignored.
#[derive(Debug)]
pub enum StripeEvent {
    CheckoutCompleted(CheckoutSession),
    CheckoutExpired(CheckoutSession),
    Other(String),
}

#[derive(Deserialize)]
struct RawEvent {
    #[serde(rename = "type")]
    kind: String,
    data: RawEventData,
}

#[derive(Deserialize)]
struct RawEventData {
    object: serde_json::Value,
}

impl StripeEvent {
    pub fn parse(payload: &[u8]) -> serde_json::Result<Self> {
        let event: RawEvent = serde_json::from_slice(payload)?;

        Ok(match event.kind.as_str() {
            "checkout.session.completed" => Self::CheckoutCompleted(serde_json::from_value(event.data.object)?),
            "checkout.session.expired" => Self::CheckoutExpired(serde_json::from_value(event.data.object)?),
            _ => Self::Other(event.kind),
        })
    }
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum SignatureError {
    #[error("the Stripe-Signature header is malformed")]
    Malformed,
    #[error("the webhook is too old")]
    Expired,
    #[error("the signature doesn't match")]
    Mismatch,
}

/// Checks a webhook's `Stripe-Signature` header (`t=<unix time>,v1=<hex HMAC>`): the HMAC-SHA256
/// of `"<t>.<payload>"`, keyed with the webhook secret.
pub fn verify_signature(payload: &[u8], header: &str, secret: &str) -> Result<(), SignatureError> {
    let mut timestamp = None;
    let mut signatures = Vec::new();

    for part in header.split(',') {
        match part.split_once('=') {
            Some(("t", value)) => timestamp = value.parse::<i64>().ok(),
            Some(("v1", value)) => signatures.extend(hex::decode(value).ok()),
            _ => {}
        }
    }

    let timestamp = timestamp.ok_or(SignatureError::Malformed)?;
    if signatures.is_empty() {
        return Err(SignatureError::Malformed);
    }
    if (unix_now() - timestamp).abs() > TOLERANCE_SECONDS {
        return Err(SignatureError::Expired);
    }

    // `verify_slice` compares in constant time, so timing doesn't leak how much matched.
    signatures
        .iter()
        .any(|signature| mac(payload, timestamp, secret).verify_slice(signature).is_ok())
        .then_some(())
        .ok_or(SignatureError::Mismatch)
}

/// Builds a `Stripe-Signature` header the way Stripe does. Used by tests to send signed webhooks.
pub fn sign(payload: &[u8], secret: &str) -> String {
    let timestamp = unix_now();
    let signature = hex::encode(mac(payload, timestamp, secret).finalize().into_bytes());

    format!("t={timestamp},v1={signature}")
}

fn mac(payload: &[u8], timestamp: i64, secret: &str) -> Hmac<Sha256> {
    let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).expect("HMAC accepts keys of any length");
    mac.update(timestamp.to_string().as_bytes());
    mac.update(b".");
    mac.update(payload);
    mac
}

fn unix_now() -> i64 {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("the clock is after 1970")
        .as_secs();
    i64::try_from(seconds).expect("the time fits in an i64")
}

#[cfg(test)]
mod tests {
    use super::*;

    const SECRET: &str = "whsec_test";

    #[test]
    fn a_signed_payload_verifies() {
        let payload = br#"{"type":"checkout.session.completed"}"#;

        assert_eq!(verify_signature(payload, &sign(payload, SECRET), SECRET), Ok(()));
    }

    #[test]
    fn a_changed_payload_fails() {
        let header = sign(br#"{"amount":100}"#, SECRET);

        assert_eq!(
            verify_signature(br#"{"amount":1}"#, &header, SECRET),
            Err(SignatureError::Mismatch)
        );
    }

    #[test]
    fn the_wrong_secret_fails() {
        let payload = b"{}";

        assert_eq!(
            verify_signature(payload, &sign(payload, "whsec_other"), SECRET),
            Err(SignatureError::Mismatch)
        );
    }

    #[test]
    fn an_old_signature_fails() {
        let payload = b"{}";
        let signature = hex::encode(mac(payload, 1_000, SECRET).finalize().into_bytes());

        assert_eq!(
            verify_signature(payload, &format!("t=1000,v1={signature}"), SECRET),
            Err(SignatureError::Expired)
        );
    }

    #[test]
    fn a_garbled_header_fails() {
        assert_eq!(
            verify_signature(b"{}", "nonsense", SECRET),
            Err(SignatureError::Malformed)
        );
    }

    #[test]
    fn checkout_completed_events_parse() {
        let payload = br#"{
            "id": "evt_1",
            "type": "checkout.session.completed",
            "data": { "object": {
                "id": "cs_test_1",
                "payment_status": "paid",
                "customer_details": { "email": "ada@example.com" }
            } }
        }"#;

        let StripeEvent::CheckoutCompleted(session) = StripeEvent::parse(payload).unwrap() else {
            panic!("expected a checkout.session.completed event");
        };
        assert_eq!(session.id, "cs_test_1");
        assert_eq!(session.payment_status, "paid");
        assert_eq!(
            session.customer_details.unwrap().email.as_deref(),
            Some("ada@example.com")
        );
    }

    #[test]
    fn other_events_are_kept_by_name() {
        let payload = br#"{ "type": "invoice.paid", "data": { "object": {} } }"#;

        assert!(matches!(StripeEvent::parse(payload).unwrap(), StripeEvent::Other(kind) if kind == "invoice.paid"));
    }
}
