use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema().alter("enum_groups", |table| {
        table.soft_deletes();
    }).await
}
