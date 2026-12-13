use laravel::db::AnyTransaction;

const GROUPS: &[(&str, &str, &str)] = &[
    ("系统", "系统", "system"),
    ("用户", "用户管理", "users"),
    ("角色", "角色管理", "roles"),
    ("权限", "权限管理", "permissions"),
    ("菜单", "菜单管理", "menus"),
    ("日志", "日志", "logs"),
];

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("permissions", |table| {
            table
                .foreign_id("parent_id")
                .nullable()
                .references("permissions")
                .null_on_delete();
            table.index("parent_id");
        })
        .await?;

    // 把旧的扁平权限（按 group_name 分组）重排成树：为每个系统分组建父节点，再把子权限挂到其下。
    // 只在有存量数据时执行；全新库（migrate:fresh）由 seeder 直接播种树。
    let has_existing = tx.query("SELECT 1 FROM permissions LIMIT 1").select_one().await?.is_some();

    if has_existing {
        for &(group_name, parent_name, parent_code) in GROUPS {
            tx.query(
                "INSERT INTO permissions (name, code, group_name, description, is_system, parent_id, created_at, updated_at) \
                 VALUES (?, ?, ?, NULL, true, NULL, current_timestamp, current_timestamp)",
            )
            .bind(parent_name)
            .bind(parent_code)
            .bind(group_name)
            .statement()
            .await?;

            tx.query(
                "UPDATE permissions SET parent_id = (SELECT id FROM permissions WHERE code = ?) \
                 WHERE group_name = ? AND code <> ?",
            )
            .bind(parent_code)
            .bind(group_name)
            .bind(parent_code)
            .statement()
            .await?;
        }
    }

    tx.schema()
        .alter("permissions", |table| {
            table.drop_column("group_name");
        })
        .await?;

    Ok(())
}
