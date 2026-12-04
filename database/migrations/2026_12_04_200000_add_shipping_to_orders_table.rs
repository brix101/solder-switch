use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("orders", |table| {
            // Whole cents charged for shipping; `total` already includes it.
            table.big_integer("shipping_fee").default(0);
            // Where to send it, as entered on Stripe's page. Saved when the payment arrives.
            table.jsonb("shipping_address").nullable();
        })
        .await
}
