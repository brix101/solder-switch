use laravel::auth::{Authenticated, EmailVerification};
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde_json::json;

use crate::models::{SocialAccount, User};

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateProfile {
    #[validate(required, max_length(255))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email, ignore = user))]
    pub email: String,
}

/// The settings page: profile, connected accounts and password, each with its own form.
pub async fn edit(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let linked = SocialAccount::query()
        .filter(SocialAccount::user_id.eq(user.id))
        .get()
        .await?;

    let connections: Vec<_> = SocialAccount::PROVIDERS
        .iter()
        .map(|provider| {
            json!({
                "provider": provider.as_str(),
                "name": SocialAccount::provider_name(provider),
                "connected": linked.iter().any(|account| &account.provider == provider),
            })
        })
        .collect();

    Ok(inertia::render(
        "account/Settings",
        props! {
            hasPassword => user.password.is_some(),
            connections => connections,
        },
    ))
}

pub async fn update(
    Authenticated(mut user): Authenticated<User>,
    verification: EmailVerification<User>,
    Valid(input): Valid<UpdateProfile>,
) -> laravel::Result<Redirect> {
    let email_changed = input.email != user.email;

    update!(user {
        name: input.name,
        email: input.email,
    })
    .await?;

    // A new address isn't verified yet, and verified addresses bring in guest orders.
    if email_changed {
        update!(user {
            email_verified_at: None::<Timestamp>
        })
        .await?;
        verification.send_link(&user).await?;
        inertia::flash(
            "success",
            format!("Your profile was saved. We sent a link to {} to verify it.", user.email),
        )?;
    } else {
        inertia::flash("success", "Your profile was saved.")?;
    }

    Ok(Redirect::back())
}
