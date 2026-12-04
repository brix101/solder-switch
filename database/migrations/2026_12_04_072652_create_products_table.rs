use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("products", |table| {
            table.id();
            table.string("name");
            table.string("slug").unique();
            table.text("description");
            // Whole cents: 12999 is $129.99.
            table.integer("price");
            table.integer("stock").default(0);
            table.boolean("published").default(false);
            table.timestamps();
        })
        .await
}
