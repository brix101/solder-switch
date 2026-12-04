use laravel::auth::Auth;
use laravel::auth::social::{self, Provider};
use laravel::db;
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::http::handlers::dashboard;
use crate::models::{Order, SocialAccount, User};

pub async fn redirect(Params(provider): Params<Provider>) -> laravel::Result<Redirect> {
    social::redirect(provider)
}

/// Logs a guest in, or links the provider to the account of someone already logged in.
pub async fn callback(Params(provider): Params<Provider>, auth: Auth<User>) -> laravel::Result<Redirect> {
    let current_user = auth.user().await?;

    let profile = match social::user(provider).await {
        Ok(profile) => profile,
        Err(social::Error::Denied) if current_user.is_some() => return Ok(Redirect::to("/account")),
        Err(social::Error::Denied) => {
            return Ok(Redirect::to("/login").with("status", "Google sign-in was cancelled."));
        }
        Err(error) => return Err(error.into()),
    };

    if let Some(user) = current_user {
        connect(&user, &profile).await?;
        return Ok(Redirect::to("/account"));
    }

    let Some(user) = find_or_create_user(&profile).await? else {
        return Ok(Redirect::to("/login").with(
            "status",
            "Google couldn't confirm your email address, so we can't sign you in with it.",
        ));
    };

    auth.login(&user).remember(true).await?;
    Order::link_guest_orders(&user).await?;

    Ok(Redirect::intended(dashboard::show, ()))
}

/// Links the profile to the logged-in user. Their session already proves who they are, so the
/// email at the provider doesn't have to match or be verified.
async fn connect(user: &User, profile: &social::User) -> laravel::Result<()> {
    let name = SocialAccount::provider_name(&profile.provider);
    let linked = SocialAccount::first_where(
        SocialAccount::provider.eq(&profile.provider) & SocialAccount::provider_id.eq(&profile.id),
    )
    .await?;
    let has_one = SocialAccount::query()
        .filter(SocialAccount::user_id.eq(user.id) & SocialAccount::provider.eq(&profile.provider))
        .count()
        .await?
        > 0;

    let (kind, message) = match linked {
        Some(account) if account.user_id == user.id => ("success", format!("{name} is already connected.")),
        Some(_) => (
            "error",
            format!("That {name} account is already connected to another account here."),
        ),
        None if has_one => (
            "error",
            format!("Another {name} account is already connected. Disconnect it first."),
        ),
        None => {
            create!(SocialAccount {
                user_id: user.id,
                provider: profile.provider.clone(),
                provider_id: profile.id.clone(),
            })
            .await?;
            ("success", format!("{name} is connected. You can now log in with it."))
        }
    };

    laravel::inertia::flash(kind, message)?;

    Ok(())
}

/// The user for a provider's profile: by the provider's ID first, never by email alone, so a
/// changed address at Google still finds the same account.
async fn find_or_create_user(profile: &social::User) -> laravel::Result<Option<User>> {
    let linked = SocialAccount::first_where(
        SocialAccount::provider.eq(&profile.provider) & SocialAccount::provider_id.eq(&profile.id),
    )
    .await?;

    if let Some(account) = linked {
        return User::find(account.user_id).await;
    }

    // Only an address the provider verified may match an existing account.
    let Some(email) = profile.verified_email().map(str::to_lowercase) else {
        return Ok(None);
    };

    db::transaction(async |_tx| {
        let user = match User::first_where(User::email.eq(&email)).await? {
            Some(mut user) => {
                // Someone may have signed up with this address and a password without owning it.
                // Google says the real owner is here, so that password must stop working.
                if user.email_verified_at.is_none() {
                    update!(user {
                        password: None::<laravel::hash::PasswordHash>,
                        email_verified_at: laravel::now(),
                    })
                    .await?;
                }
                user
            }
            None => {
                create!(User {
                    name: profile.name.clone().unwrap_or_else(|| email.clone()),
                    email: email.clone(),
                    email_verified_at: laravel::now(),
                })
                .await?
            }
        };

        create!(SocialAccount {
            user_id: user.id,
            provider: profile.provider.clone(),
            provider_id: profile.id.clone(),
        })
        .await?;

        Ok(Some(user))
    })
    .await
}
