use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("roles", |table| {
            table.id();
            table.string("name");
            table.string("code").unique();
            table.text("description").nullable();
            table.boolean("is_system").default(false);
            table.timestamps();
        })
        .await
}
