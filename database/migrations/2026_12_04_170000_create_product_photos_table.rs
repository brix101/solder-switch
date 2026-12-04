use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("product_photos", |table| {
            table.id();
            table.foreign_id("product_id").constrained().cascade_on_delete();
            // Where the file is on the product photos disk.
            table.string("path");
            // The order on the product page. The lowest is the main photo, used in the shop and cart.
            table.integer("position").default(0);
            table.timestamps();

            table.index(["product_id", "position"]);
        })
        .await
}
