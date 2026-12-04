use laravel::db::AnyTransaction;

/// Each product's single photo becomes its main photo in `product_photos`. The files stay where
/// they are; only the rows move.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(
        "INSERT INTO product_photos (product_id, path, position, created_at, updated_at)
         SELECT id, photo_path, 0, NOW(), NOW() FROM products WHERE photo_path IS NOT NULL",
    )
    .statement()
    .await?;

    tx.schema()
        .alter("products", |table| {
            table.drop_column("photo_path");
        })
        .await
}
