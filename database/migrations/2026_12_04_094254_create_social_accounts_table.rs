use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("social_accounts", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            // The provider's name, such as `google`.
            table.string("provider");
            // The user's ID at the provider. It stays the same when they change their email there.
            table.string("provider_id");
            table.timestamps();

            // One account at the provider signs in to one user...
            table.unique(["provider", "provider_id"]);
            // ...and each user links at most one account per provider.
            table.unique(["user_id", "provider"]);
        })
        .await
}
