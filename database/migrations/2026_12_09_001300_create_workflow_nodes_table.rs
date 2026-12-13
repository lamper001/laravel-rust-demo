use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("workflow_nodes", |table| {
            table.id();
            table
                .foreign_id("workflow_definition_id")
                .references("workflow_definitions")
                .cascade_on_delete();
            table.string("name");
            table.big_integer("sort_order").default(0);
            table.string("approver_type");
            table.string("approver_value").nullable();
            table.string("sign_type").default("any");
            table.timestamps();
            table.index(["workflow_definition_id", "sort_order"]);
        })
        .await
}
