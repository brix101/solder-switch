use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia;
use laravel::prelude::*;

use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct UpdatePassword {
    #[validate(required, current_password)]
    pub current_password: Password,
    #[validate(required, password, confirmed)]
    pub password: Password,
}

/// Changing the password also signs out every other device, so a stolen session stops working.
pub async fn update(auth: Auth<User>, Valid(input): Valid<UpdatePassword>) -> laravel::Result<Redirect> {
    auth.update_password(&input.password).await?;

    inertia::flash("success", "Your password was changed. Other devices were signed out.")?;

    Ok(Redirect::back())
}
