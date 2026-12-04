use laravel::auth::{Auth, Authenticated};
use laravel::hash::Password;
use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct UpdatePassword {
    /// Left out by accounts that signed up with Google and are setting their first password.
    pub current_password: Option<Password>,
    #[validate(required, password, confirmed)]
    pub password: Password,
}

/// Changes the password, or sets a first one for a Google-only account. Either way every other
/// device is signed out, so a stolen session stops working.
pub async fn update(
    Authenticated(user): Authenticated<User>,
    auth: Auth<User>,
    Valid(input): Valid<UpdatePassword>,
) -> laravel::Result<Redirect> {
    let had_password = user.password.is_some();

    if had_password {
        let correct = match &input.current_password {
            Some(current) => auth.check_password(current).await?,
            None => false,
        };
        if !correct {
            invalid!(current_password => "The password is incorrect.");
        }
    }

    auth.update_password(&input.password).await?;

    let message = if had_password {
        "Your password was changed. Other devices were signed out."
    } else {
        "Your password was set. You can now also log in with your email."
    };
    inertia::flash("success", message)?;

    Ok(Redirect::back())
}
