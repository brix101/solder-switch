use laravel::auth::social::Provider;
use laravel::model::model;
use laravel::time::Timestamp;

/// A sign-in method from another site, such as Google, linked to a user.
#[model]
pub struct SocialAccount {
    pub id: i64,
    pub user_id: u64,
    pub provider: Provider,
    pub provider_id: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
