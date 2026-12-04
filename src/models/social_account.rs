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

impl SocialAccount {
    /// The providers people can sign in with, in the order Settings lists them.
    pub const PROVIDERS: [Provider; 1] = [Provider::GOOGLE];

    pub fn provider_name(provider: &Provider) -> &'static str {
        match provider.as_str() {
            "google" => "Google",
            "github" => "GitHub",
            "microsoft" => "Microsoft",
            _ => "that account",
        }
    }
}
