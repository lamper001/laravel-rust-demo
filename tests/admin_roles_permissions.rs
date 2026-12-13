mod support;

use app::models::{Permission, Role};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn admins_can_manage_roles_and_sync_permissions(app: Application) -> laravel::Result<()> {
    let admin = support::admin().await?;
    let permission = create!(Permission::factory() {
        code: "custom.permission",
        name: "自定义权限",
    })
    .await?;
    let permission_id = permission.id.to_string();

    app.post("/admin/roles")
        .acting_as(&admin)
        .form([
            ("name", "自定义角色"),
            ("code", "custom_role"),
            ("permission_ids[]", permission_id.as_str()),
        ])
        .await
        .assert_redirect_to("/admin/roles");

    let role = Role::first_where(Role::code.eq("custom_role"))
        .await?
        .expect("created role");

    app.assert_database_has(
        "permission_role",
        json!({ "role_id": role.id, "permission_id": permission.id }),
    )
    .await;
    app.assert_database_has("audit_logs", json!({ "action": "roles.create" }))
        .await;

    app.put(format!("/admin/roles/{}/permissions", role.id))
        .acting_as(&admin)
        .form(Vec::<(&str, &str)>::new())
        .await
        .assert_redirect();

    app.assert_database_missing("permission_role", json!({ "role_id": role.id }))
        .await;
    app.assert_database_has("audit_logs", json!({ "action": "roles.assign_permissions" }))
        .await;

    app.delete(format!("/admin/roles/{}", role.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/roles");

    Ok(())
}

#[laravel::test]
async fn system_roles_cannot_be_deleted(app: Application) -> laravel::Result<()> {
    let admin = support::admin().await?;
    let system_role = Role::first_where(Role::code.eq("super_admin"))
        .await?
        .expect("seeded super admin role");

    app.delete(format!("/admin/roles/{}", system_role.id))
        .acting_as(&admin)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn admins_can_manage_custom_permissions(app: Application) -> laravel::Result<()> {
    let admin = support::admin().await?;

    app.post("/admin/permissions")
        .acting_as(&admin)
        .form([("name", "自定义权限"), ("code", "custom.permission")])
        .await
        .assert_redirect_to("/admin/permissions");

    let permission = Permission::first_where(Permission::code.eq("custom.permission"))
        .await?
        .expect("created permission");

    app.assert_database_has("audit_logs", json!({ "action": "permissions.create" }))
        .await;

    app.put(format!("/admin/permissions/{}", permission.id))
        .acting_as(&admin)
        .form([("name", "更新后的权限"), ("code", "custom.permission")])
        .await
        .assert_redirect();

    app.assert_database_has("permissions", json!({ "id": permission.id, "name": "更新后的权限" }))
        .await;

    app.delete(format!("/admin/permissions/{}", permission.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/permissions");

    app.assert_database_has("permissions", json!({ "id": permission.id }))
        .await;
    app.assert_database_missing("permissions", json!({ "id": permission.id, "deleted_at": null }))
        .await;

    Ok(())
}

#[laravel::test]
async fn system_permissions_cannot_be_deleted(app: Application) -> laravel::Result<()> {
    let admin = support::admin().await?;
    let permission = Permission::first_where(Permission::code.eq("users.view"))
        .await?
        .expect("seeded permission");

    app.delete(format!("/admin/permissions/{}", permission.id))
        .acting_as(&admin)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn permission_parent_cannot_create_a_cycle(app: Application) -> laravel::Result<()> {
    let admin = support::admin().await?;
    let parent = create!(Permission::factory() {
        name: "父权限",
        code: "cycle_parent_perm",
    })
    .await?;
    let child = create!(Permission::factory() {
        name: "子权限",
        code: "cycle_child_perm",
        parent_id: Some(parent.id),
    })
    .await?;
    let child_id = child.id.to_string();

    app.put(format!("/admin/permissions/{}", parent.id))
        .acting_as(&admin)
        .form([
            ("name", "父权限"),
            ("code", "cycle_parent_perm"),
            ("parent_id", child_id.as_str()),
        ])
        .await
        .assert_invalid(&["parent_id"])
        .assert_invalid_messages(&[("parent_id", "父权限不能是自己的子权限。")]);

    Ok(())
}

#[laravel::test]
async fn permissions_with_children_cannot_be_deleted(app: Application) -> laravel::Result<()> {
    let admin = support::admin().await?;
    let parent = create!(Permission::factory() {
        name: "父权限",
        code: "delete_parent_perm",
    })
    .await?;
    create!(Permission::factory() {
        name: "子权限",
        code: "delete_child_perm",
        parent_id: Some(parent.id),
    })
    .await?;

    app.delete(format!("/admin/permissions/{}", parent.id))
        .acting_as(&admin)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn granting_a_parent_permission_includes_its_children(_app: Application) -> laravel::Result<()> {
    let user = support::user_with_permissions(&["users"]).await?;

    assert!(user.has_permission("users.view").await?);
    assert!(user.has_permission("users.create").await?);
    assert!(!user.has_permission("roles.view").await?);

    Ok(())
}
