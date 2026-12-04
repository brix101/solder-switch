use laravel::auth::Auth;
use laravel::http::{Next, Request, Response, middleware};

use crate::models::{AdminPolicy, User};

/// Lets only admins through. Guard every `/admin` route with this, so a new admin page can't be left open by mistake.
#[middleware]
pub async fn ensure_admin(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    auth.authorize(AdminPolicy::access, ()).await?;

    Ok(next.run(request).await)
}
