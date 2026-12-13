use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("workflow_definitions", |table| {
            table.id();
            table.string("name");
            table.string("code").unique();
            table.text("description").nullable();
            table.boolean("is_active").default(true);
            table.timestamps();
            table.soft_deletes();
        })
        .await
}
