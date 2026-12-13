use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("audit_logs", |table| {
            table.string("user_name").nullable();
        })
        .await
}
