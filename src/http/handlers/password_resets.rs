use laravel::auth::Passwords;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct ForgotPassword {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
}

#[laravel::input]
#[validate(anyone)]
pub struct ResetPassword {
    #[validate(required)]
    token: String,
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required, password, confirmed)]
    password: Password,
}

#[laravel::query]
pub struct ResetLink {
    #[default]
    email: String,
}

/// The "forgot your password?" form.
pub async fn create() -> Page {
    inertia::render("auth/ForgotPassword", props! {})
}

/// Emails a reset link. The message is the same whether or not the account exists, so the form
/// can't be used to find out who shops here.
pub async fn store(passwords: Passwords<User>, Valid(form): Valid<ForgotPassword>) -> laravel::Result<Redirect> {
    passwords.send_reset_link(&form.email).await?;

    Ok(Redirect::back().with(
        "status",
        "If that email has an account, we've sent it a link to reset the password.",
    ))
}

/// The page the emailed link opens.
#[laravel::auth::page(reset_password)]
pub async fn edit(
    passwords: Passwords<User>,
    Params(token): Params<String>,
    Query(ResetLink { email }): Query<ResetLink>,
) -> laravel::Result<Response> {
    if passwords.validate(&email, &token).await?.is_none() {
        return Ok(Redirect::to("/forgot-password")
            .with(
                "status",
                "That reset link has expired or was already used. Enter your email for a new one.",
            )
            .into_response());
    }

    Ok(inertia::render("auth/ResetPassword", props! { "token" => token, "email" => email }).into_response())
}

/// Saves the new password and signs the account out everywhere; the customer then logs in with it.
pub async fn update(passwords: Passwords<User>, Valid(form): Valid<ResetPassword>) -> laravel::Result<Redirect> {
    passwords.reset(&form.email, &form.token, &form.password).await?;

    Ok(Redirect::to("/login").with("status", "Your password was reset. You can log in with it now."))
}
