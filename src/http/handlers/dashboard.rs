use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{AdminPolicy, User};

#[laravel::auth::page(home)]
pub async fn show(user: Authenticated<User>) -> laravel::Result<Page> {
    let can_view_admin = user.can(AdminPolicy::view_dashboard, ()).await?;

    Ok(inertia::render(
        "Dashboard",
        props! {
            name => &user.name,
            email => &user.email,
            canViewAdmin => can_view_admin,
        },
    ))
}
