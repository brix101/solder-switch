use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("product_photos", |table| {
            // Resized copies, made by a queued job after upload. Null until it has run; pages
            // show the original until then.
            table.string("small_path").nullable();
            table.string("large_path").nullable();
        })
        .await
}
