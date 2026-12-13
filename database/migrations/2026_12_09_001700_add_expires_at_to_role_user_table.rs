use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("role_user", |table| {
            table.timestamp("expires_at").nullable();
            table.index(["expires_at"]);
        })
        .await
}
