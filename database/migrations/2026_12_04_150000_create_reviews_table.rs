use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("reviews", |table| {
            table.id();
            table.foreign_id("product_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            // 1 to 5 stars.
            table.integer("rating");
            table.text("body");
            table.timestamps();

            // One review per customer per product; they edit it rather than add another.
            table.unique(["product_id", "user_id"]);
        })
        .await
}
