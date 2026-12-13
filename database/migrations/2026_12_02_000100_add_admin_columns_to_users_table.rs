use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.boolean("is_active").default(true);
            table.boolean("is_super_admin").default(false);
            table.timestamp("last_login_at").nullable();
        })
        .await
}
