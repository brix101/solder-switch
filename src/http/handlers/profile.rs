use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateProfile {
    #[validate(required, max_length(255))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email, ignore = user))]
    pub email: String,
}

/// The settings page: profile and password, each with its own form.
pub async fn edit() -> Page {
    inertia::render("account/Settings", props! {})
}

pub async fn update(
    Authenticated(mut user): Authenticated<User>,
    Valid(input): Valid<UpdateProfile>,
) -> laravel::Result<Redirect> {
    let email_changed = input.email != user.email;

    update!(user {
        name: input.name,
        email: input.email,
    })
    .await?;

    // A new address hasn't been verified yet. This matters once verified emails unlock guest orders.
    if email_changed {
        update!(user {
            email_verified_at: None::<Timestamp>
        })
        .await?;
    }

    inertia::flash("success", "Your profile was saved.")?;

    Ok(Redirect::back())
}
