use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("audit_logs", |table| {
            table.id();
            table
                .foreign_id("user_id")
                .nullable()
                .references("users")
                .null_on_delete();
            table.string("action");
            table.string("target_type").nullable();
            table.string("target_id").nullable();
            table.text("description");
            table.string("ip_address").length(45).nullable();
            table.text("user_agent").nullable();
            table.timestamps();
            table.index(["action", "created_at"]);
            table.index(["user_id"]);
        })
        .await
}
