use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("products", |table| {
            // Postgres full-text search (english): words are stemmed, so "switch" finds "switches".
            table.full_text(["name", "description"]);
        })
        .await
}
