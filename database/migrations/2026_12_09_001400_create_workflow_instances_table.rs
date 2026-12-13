use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("workflow_instances", |table| {
            table.id();
            table
                .foreign_id("workflow_definition_id")
                .references("workflow_definitions")
                .cascade_on_delete();
            table.string("subject_type");
            table.big_integer("subject_id");
            table.string("title");
            table.string("status");
            table.big_integer("current_node_id").nullable();
            table
                .foreign_id("initiator_id")
                .references("users")
                .cascade_on_delete();
            table.timestamps();
            table.soft_deletes();
            table.index(["subject_type", "subject_id"]);
            table.index(["initiator_id"]);
        })
        .await
}
