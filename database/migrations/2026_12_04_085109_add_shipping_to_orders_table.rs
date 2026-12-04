use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("orders", |table| {
            table.string("tracking_number").nullable();
            table.timestamp("shipped_at").nullable();
        })
        .await
}
