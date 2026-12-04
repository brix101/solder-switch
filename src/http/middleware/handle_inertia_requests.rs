use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde_json::json;

use crate::models::{CartSummary, User};

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;
        let user = user.map(|user| {
            json!({
                "name": user.name,
                "email": user.email,
                "emailVerified": user.email_verified_at.is_some(),
                "isAdmin": user.is_admin,
            })
        });
        let session = request.session().ok().cloned();

        Ok(props! {
            name => laravel::config().app.name.clone(),
            loggedIn => user.is_some(),
            user => user,
            status => session.as_ref().and_then(|session| session.get::<String>("status")),
            // Lazy, so it reflects what the handler just changed in the cart.
            cart => inertia::lazy(async move || match session {
                Some(session) => CartSummary::load(&session).await,
                None => Ok(CartSummary::default()),
            }),
        })
    }

    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config.encrypt_history(true)
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
