//! The shop's policy pages. Their text lives in `resources/js/pages/policies/`; the handlers only
//! pass the facts that come from configuration, so the pages can't drift from what checkout does.

use laravel::config::mail::Mail;
use laravel::inertia::{self, Page, props};

use crate::models::shipping_rate;

pub async fn shipping() -> Page {
    inertia::render(
        "policies/Shipping",
        props! { rate => shipping_rate(), contactEmail => contact_email() },
    )
}

pub async fn returns() -> Page {
    inertia::render("policies/Returns", props! { contactEmail => contact_email() })
}

pub async fn privacy() -> Page {
    inertia::render("policies/Privacy", props! { contactEmail => contact_email() })
}

/// The address the shop's emails come from (`MAIL_FROM_ADDRESS`), which customers can reply to.
fn contact_email() -> String {
    laravel::config().section::<Mail>().from.email().to_owned()
}
