use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("products", |table| {
            // Picked by an admin to show on the home page.
            table.boolean("featured").default(false);
        })
        .await
}
