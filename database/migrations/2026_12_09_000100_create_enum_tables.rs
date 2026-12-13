use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("enum_groups", |table| {
            table.id();
            table.string("code").unique();
            table.string("name");
            table.boolean("is_system").default(false);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("enum_values", |table| {
            table.id();
            table
                .foreign_id("group_id")
                .references("enum_groups")
                .cascade_on_delete();
            table.string("code");
            table.string("label");
            table.big_integer("sort_order").default(0);
            table.boolean("is_enabled").default(true);
            table.timestamps();
            table.unique(["group_id", "code"]);
        })
        .await
}
