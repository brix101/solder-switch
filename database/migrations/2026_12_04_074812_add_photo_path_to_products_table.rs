use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("products", |table| {
            // A path on the product photos disk, such as `products/3f9c.jpg`.
            table.string("photo_path").nullable();
        })
        .await
}
