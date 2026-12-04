use laravel::auth::Authenticated;
use laravel::auth::social::Provider;
use laravel::inertia;
use laravel::prelude::*;

use crate::models::{SocialAccount, User};

/// Disconnects a provider, unless it's the only way left to log in.
pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params(provider): Params<Provider>,
) -> laravel::Result<Redirect> {
    let accounts = SocialAccount::query().filter(SocialAccount::user_id.eq(user.id));

    let name = SocialAccount::provider_name(&provider);

    if user.password.is_none() && accounts.clone().count().await? <= 1 {
        inertia::flash(
            "error",
            format!("Set a password before disconnecting {name}, or you won't be able to log in."),
        )?;
        return Ok(Redirect::back());
    }

    accounts.filter(SocialAccount::provider.eq(&provider)).delete().await?;

    inertia::flash("success", format!("{name} was disconnected."))?;

    Ok(Redirect::back())
}
