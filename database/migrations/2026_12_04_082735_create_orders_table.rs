use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("orders", |table| {
            table.id();
            // Guests can check out too, so the user is optional.
            table.foreign_id("user_id").nullable().references("users").null_on_delete();
            table.string("status").default("pending");
            // Filled in from Stripe once the customer pays.
            table.string("email").nullable();
            // Whole cents.
            table.big_integer("total");
            table.string("stripe_session_id").nullable().unique();
            table.timestamp("paid_at").nullable();
            table.timestamps();
        })
        .await
}
