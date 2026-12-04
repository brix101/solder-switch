use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("orders", |table| {
            // Copied at checkout, so the order stays right after the code is changed or deleted.
            table.string("discount_code").nullable();
            // Whole cents taken off; `total` is already after the discount.
            table.big_integer("discount").default(0);
        })
        .await
}
