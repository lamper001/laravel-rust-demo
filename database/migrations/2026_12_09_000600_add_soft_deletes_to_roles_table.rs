use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema().alter("roles", |table| {
        table.soft_deletes();
    }).await
}
