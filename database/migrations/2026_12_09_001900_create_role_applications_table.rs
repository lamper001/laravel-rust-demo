use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("role_applications", |table| {
            table.id();
            table
                .foreign_id("applicant_id")
                .references("users")
                .cascade_on_delete();
            table.json("role_ids");
            table.string("duration");
            table.timestamp("expires_at");
            table.text("reason");
            table.string("status");
            table
                .foreign_id("workflow_instance_id")
                .nullable()
                .references("workflow_instances")
                .null_on_delete();
            table.timestamps();
            table.soft_deletes();
            table.index(["applicant_id"]);
        })
        .await
}
