use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            // People who sign up with Google have no password until they set one.
            table.string("password").nullable().change();
        })
        .await
}
