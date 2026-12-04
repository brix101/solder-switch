use laravel::auth::Authenticated;
use laravel::inertia;
use laravel::model::update;
use laravel::prelude::*;

use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct AdminAccess {
    #[serde(default)]
    pub is_admin: bool,
}

/// Gives a customer admin access, or takes it away. Admins can't remove their own access, so
/// the shop always keeps at least one admin.
pub async fn update(
    Authenticated(me): Authenticated<User>,
    mut user: User,
    Valid(input): Valid<AdminAccess>,
) -> laravel::Result<Redirect> {
    if user.id == me.id && !input.is_admin {
        inertia::flash("error", "You can't remove your own admin access.")?;
        return Ok(Redirect::back());
    }

    let is_admin = input.is_admin;
    update!(user { is_admin }).await?;

    let message = if is_admin {
        format!("{} is now an admin.", user.name)
    } else {
        format!("{} is no longer an admin.", user.name)
    };
    inertia::flash("success", message)?;

    Ok(Redirect::back())
}
