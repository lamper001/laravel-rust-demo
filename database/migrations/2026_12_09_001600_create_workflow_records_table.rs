use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("workflow_records", |table| {
            table.id();
            table
                .foreign_id("workflow_instance_id")
                .references("workflow_instances")
                .cascade_on_delete();
            table
                .foreign_id("workflow_node_id")
                .nullable()
                .references("workflow_nodes")
                .null_on_delete();
            table
                .foreign_id("operator_id")
                .references("users")
                .cascade_on_delete();
            table.string("action");
            table.text("comment").nullable();
            table.timestamp("created_at");
            table.index(["workflow_instance_id"]);
        })
        .await
}
