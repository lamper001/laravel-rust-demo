use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("workflow_tasks", |table| {
            table.id();
            table
                .foreign_id("workflow_instance_id")
                .references("workflow_instances")
                .cascade_on_delete();
            table
                .foreign_id("workflow_node_id")
                .references("workflow_nodes")
                .cascade_on_delete();
            table
                .foreign_id("assignee_id")
                .references("users")
                .cascade_on_delete();
            table.string("status");
            table.string("action").nullable();
            table.text("comment").nullable();
            table.timestamp("acted_at").nullable();
            table.timestamps();
            table.index(["workflow_instance_id", "status"]);
            table.index(["assignee_id", "status"]);
        })
        .await
}
