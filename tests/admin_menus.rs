mod support;

use app::models::Menu;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn admins_can_manage_menus(app: Application) -> laravel::Result<()> {
    let admin = support::admin().await?;
    let group = Menu::first_where(Menu::code.eq("system_group"))
        .await?
        .expect("seeded menu group");
    let group_id = group.id.to_string();

    app.post("/admin/menus")
        .acting_as(&admin)
        .form([
            ("title", "自定义菜单"),
            ("code", "custom_menu"),
            ("path", "/admin/custom"),
            ("parent_id", group_id.as_str()),
            ("permission_code", "users.view"),
            ("sort_order", "20"),
            ("is_visible", "1"),
        ])
        .await
        .assert_redirect_to("/admin/menus");

    let menu = Menu::first_where(Menu::code.eq("custom_menu"))
        .await?
        .expect("created menu");

    app.assert_database_has("menus", json!({ "id": menu.id, "permission_code": "users.view" }))
        .await;
    app.assert_database_has("audit_logs", json!({ "action": "menus.create" }))
        .await;

    app.put(format!("/admin/menus/{}", menu.id))
        .acting_as(&admin)
        .form([
            ("title", "更新后的菜单"),
            ("code", "custom_menu"),
            ("path", "/admin/custom"),
            ("parent_id", group_id.as_str()),
            ("permission_code", "users.view"),
            ("sort_order", "21"),
            ("is_visible", "1"),
        ])
        .await
        .assert_redirect();

    app.assert_database_has("menus", json!({ "id": menu.id, "title": "更新后的菜单" }))
        .await;

    app.delete(format!("/admin/menus/{}", menu.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/menus");

    Ok(())
}

#[laravel::test]
async fn menu_parent_cannot_create_a_cycle(app: Application) -> laravel::Result<()> {
    let admin = support::admin().await?;
    let parent = create!(Menu::factory() {
        title: "父菜单",
        code: "cycle_parent",
        parent_id: None::<i64>,
    })
    .await?;
    let child = create!(Menu::factory() {
        title: "子菜单",
        code: "cycle_child",
        parent_id: Some(parent.id),
    })
    .await?;
    let child_id = child.id.to_string();

    app.put(format!("/admin/menus/{}", parent.id))
        .acting_as(&admin)
        .form([
            ("title", "父菜单"),
            ("code", "cycle_parent"),
            ("path", "/dashboard"),
            ("parent_id", child_id.as_str()),
            ("sort_order", "0"),
            ("is_visible", "1"),
        ])
        .await
        .assert_invalid(&["parent_id"])
        .assert_invalid_messages(&[("parent_id", "父菜单不能是自己的子菜单。")]);

    Ok(())
}

#[laravel::test]
async fn system_menus_cannot_be_deleted(app: Application) -> laravel::Result<()> {
    let admin = support::admin().await?;
    let menu = Menu::first_where(Menu::code.eq("users"))
        .await?
        .expect("seeded users menu");

    app.delete(format!("/admin/menus/{}", menu.id))
        .acting_as(&admin)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn shared_menus_are_filtered_by_permissions(app: Application) -> laravel::Result<()> {
    let limited = support::user_with_permissions(&["users.view"]).await?;

    app.get("/admin/users")
        .acting_as(&limited)
        .await
        .assert_inertia()
        .satisfies("auth.menus", |menus: serde_json::Value| {
            let text = menus.to_string();
            text.contains("users") && !text.contains("roles")
        });

    Ok(())
}
