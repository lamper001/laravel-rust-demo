use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("roles", |table| {
            table
                .foreign_id("approval_workflow_id")
                .nullable()
                .references("workflow_definitions")
                .null_on_delete();
        })
        .await
}
