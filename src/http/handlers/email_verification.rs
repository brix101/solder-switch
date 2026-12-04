use laravel::auth::{Authenticated, EmailVerification, InvalidVerificationLink, MustVerifyEmail};
use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::url::InvalidSignature;

use crate::http::handlers::dashboard;
use crate::models::{Order, User};

/// Asks the customer to check their inbox.
#[laravel::auth::page(verification_notice)]
pub async fn show(user: Authenticated<User>) -> Response {
    if user.has_verified_email() {
        return Redirect::intended(dashboard::show, ()).into_response();
    }

    inertia::render("account/VerifyEmail", props! { "email" => &user.email }).into_response()
}

/// Sends a new link.
pub async fn store(user: Authenticated<User>, verification: EmailVerification<User>) -> laravel::Result<Redirect> {
    if user.has_verified_email() {
        return Ok(Redirect::intended(dashboard::show, ()));
    }

    verification.send_link(&user).await?;

    inertia::flash("success", format!("We sent a new link to {}.", user.email))?;

    Ok(Redirect::back())
}

/// The link from the email. A verified address also brings in the orders placed as a guest with it.
#[laravel::auth::page(verify_email)]
pub async fn verify(verification: EmailVerification<User>) -> laravel::Result<Redirect> {
    let user = match verification.verify().await {
        Ok(user) => user,
        Err(error) if error.is::<InvalidSignature>() || error.is::<InvalidVerificationLink>() => {
            inertia::flash(
                "error",
                "That link has expired or was for an older email address. Ask for a new one below.",
            )?;
            return Ok(Redirect::to("/verify-email"));
        }
        Err(error) => return Err(error),
    };

    let linked = Order::link_guest_orders(&user).await?;
    let message = match linked {
        0 => "Your email is verified.".to_owned(),
        1 => "Your email is verified, and we added an earlier order you placed with it.".to_owned(),
        count => format!("Your email is verified, and we added {count} earlier orders you placed with it."),
    };
    inertia::flash("success", message)?;

    Ok(Redirect::intended(dashboard::show, ()))
}
