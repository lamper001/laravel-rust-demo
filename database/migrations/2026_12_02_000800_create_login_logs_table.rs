use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("login_logs", |table| {
            table.id();
            table
                .foreign_id("user_id")
                .nullable()
                .references("users")
                .null_on_delete();
            table.string("email");
            table.string("event");
            table.boolean("successful");
            table.string("ip_address").length(45).nullable();
            table.text("user_agent").nullable();
            table.timestamps();
            table.index(["email", "created_at"]);
        })
        .await
}
