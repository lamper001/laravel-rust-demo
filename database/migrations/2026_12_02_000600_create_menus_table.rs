use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("menus", |table| {
            table.id();
            table
                .foreign_id("parent_id")
                .nullable()
                .references("menus")
                .null_on_delete();
            table.string("title");
            table.string("code").unique();
            table.string("path");
            table.string("icon").nullable();
            table.integer("sort_order").default(0);
            table.string("permission_code").nullable();
            table.boolean("is_visible").default(true);
            table.boolean("is_system").default(false);
            table.timestamps();
            table.index(["parent_id", "sort_order"]);
        })
        .await
}
