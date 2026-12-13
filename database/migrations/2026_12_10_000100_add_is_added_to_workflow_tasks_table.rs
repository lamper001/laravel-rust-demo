use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("workflow_tasks", |table| {
            table.boolean("is_added").default(false);
        })
        .await
}
