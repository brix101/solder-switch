use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};

use crate::models::User;

pub async fn show(auth: Auth<User>) -> laravel::Result<Page> {
    let logged_in = auth.check().await?;

    Ok(inertia::render("Home", props! { loggedIn => logged_in }))
}
