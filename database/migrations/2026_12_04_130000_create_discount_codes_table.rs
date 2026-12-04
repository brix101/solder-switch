use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("discount_codes", |table| {
            table.id();
            // Stored uppercase; customers can type it in any case.
            table.string("code").unique();
            // `percent` or `fixed`.
            table.string("kind");
            // A percentage (1 to 100) for `percent`, whole cents for `fixed`.
            table.integer("value");
            // The last day the code works (UTC). No date means it never expires.
            table.date("expires_on").nullable();
            table.timestamps();
        })
        .await
}
