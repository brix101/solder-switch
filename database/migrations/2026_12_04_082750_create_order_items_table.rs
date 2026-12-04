use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("order_items", |table| {
            table.id();
            table.foreign_id("order_id").constrained().cascade_on_delete();
            // Kept when a product is deleted later; the name and price below are the record.
            table.foreign_id("product_id").nullable().references("products").null_on_delete();
            table.string("name");
            // Whole cents, as charged.
            table.integer("price");
            table.integer("quantity");
            table.timestamps();
        })
        .await
}
