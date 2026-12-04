mod products;

use laravel::db::seeder;
use laravel::model::create;

use crate::models::User;

pub use products::products;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    // User::factory().count(10).create().await?;

    create!(User::factory() {
        name: "Test User",
        email: "test@example.com",
        is_admin: true,
    })
    .await?;

    products().await?;

    Ok(())
}
