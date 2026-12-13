mod support;

use app::actions::rbac;
use app::models::{AuditLog, EnumGroup, EnumValue, Role, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

#[laravel::test]
async fn user_creation_requires_valid_input(app: Application) -> laravel::Result<()> {
    let admin = support::admin().await?;

    app.post("/admin/users")
        .acting_as(&admin)
        .from("/admin/users/create")
        .form([
            ("name", ""),
            ("email", "not-an-email"),
            ("username", ""),
            ("password", "short"),
            ("password_confirmation", "different"),
        ])
        .await
        .assert_redirect_back_with_errors(&["name", "email", "username", "password"])
        .assert_invalid_messages(&[
            ("name", "请输入姓名。"),
            ("email", "请输入有效的邮箱地址。"),
            ("username", "请输入用户名。"),
        ]);

    Ok(())
}

#[laravel::test]
async fn admins_can_create_update_and_delete_users(app: Application) -> laravel::Result<()> {
    let admin = support::admin().await?;
    let role = create!(Role::factory() {
        name: "测试角色",
        code: "test_role",
    })
    .await?;
    let role_id = role.id.to_string();

    app.post("/admin/users")
        .acting_as(&admin)
        .form([
            ("name", "测试用户"),
            ("email", "Managed@Example.com"),
            ("username", "Managed_User"),
            ("password", "secret123"),
            ("password_confirmation", "secret123"),
            ("role_ids[]", role_id.as_str()),
        ])
        .await
        .assert_redirect_to("/admin/users");

    app.assert_database_has(
        "users",
        json!({ "name": "测试用户", "email": "managed@example.com", "username": "managed_user" }),
    )
    .await;

    let user = User::first_where(User::email.eq("managed@example.com"))
        .await?
        .expect("created user");

    assert!(laravel::hash::check("secret123", &user.password).await);

    app.assert_database_has("role_user", json!({ "user_id": user.id, "role_id": role.id }))
        .await;
    app.assert_database_has(
        "audit_logs",
        json!({ "action": "users.create", "user_name": admin.name.as_str(), "method": "POST", "path": "/admin/users" }),
    )
    .await;

    app.put(format!("/admin/users/{}", user.id))
        .acting_as(&admin)
        .form([
            ("name", "更新后的用户"),
            ("email", "managed@example.com"),
            ("username", "managed_user"),
            ("is_active", "1"),
        ])
        .await
        .assert_redirect();

    app.assert_database_has("users", json!({ "id": user.id, "name": "更新后的用户" }))
        .await;
    app.assert_database_has("audit_logs", json!({ "action": "users.update" }))
        .await;

    app.delete(format!("/admin/users/{}", user.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/users");

    app.assert_database_has("users", json!({ "id": user.id })).await;
    app.assert_database_missing("users", json!({ "id": user.id, "deleted_at": null }))
        .await;
    app.assert_database_has("audit_logs", json!({ "action": "users.delete" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn the_users_index_supports_pagination_and_search(app: Application) -> laravel::Result<()> {
    let admin = support::admin().await?;
    User::factory().count(20).create().await?;

    app.get("/admin/users?page=2")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Admin/Users/Index")
        .has("users.data");

    app.get("/admin/users?search=admin@example.com")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Admin/Users/Index")
        .has("users.data");

    Ok(())
}

#[laravel::test]
async fn the_users_index_serializes_roles(app: Application) -> laravel::Result<()> {
    let admin = support::admin().await?;
    let role = create!(Role::factory() {
        name: "索引角色",
        code: "index_role",
    })
    .await?;
    let user = create!(User::factory() {
        name: "带角色用户",
        email: "with-role@example.com",
    })
    .await?;
    user.roles().attach(&role).await?;

    app.get("/admin/users")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Admin/Users/Index")
        .satisfies("users.data", |users: serde_json::Value| {
            users.to_string().contains("索引角色")
        });

    Ok(())
}

#[laravel::test]
async fn the_users_index_exposes_user_status_options(app: Application) -> laravel::Result<()> {
    let admin = support::admin().await?;
    let group = create!(EnumGroup {
        code: "user_status",
        name: "用户状态",
        is_system: true,
    })
    .await?;
    create!(EnumValue {
        group_id: group.id,
        code: "active",
        label: "启用",
        sort_order: 0,
        is_enabled: true,
    })
    .await?;

    app.get("/admin/users")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Admin/Users/Index")
        .satisfies("statusOptions", |options: serde_json::Value| {
            options.to_string().contains("启用")
        });

    Ok(())
}

#[laravel::test]
async fn audit_logs_redact_sensitive_params(app: Application) -> laravel::Result<()> {
    let admin = support::admin().await?;

    app.post("/admin/users")
        .acting_as(&admin)
        .form([
            ("name", "测试用户"),
            ("email", "secret-test@example.com"),
            ("username", "secret_test"),
            ("password", "super-secret-password"),
            ("password_confirmation", "super-secret-password"),
        ])
        .await
        .assert_redirect_to("/admin/users");

    let log = AuditLog::first_where(AuditLog::action.eq("users.create"))
        .await?
        .expect("audit log");

    let params = log.params.unwrap_or_default();
    assert!(params.contains("***"));
    assert!(!params.contains("super-secret-password"));

    Ok(())
}

#[laravel::test]
async fn show_displays_role_expiry(app: Application) -> laravel::Result<()> {
    let admin = support::admin().await?;
    let user = User::factory().create().await?;
    let role = create!(Role {
        name: "临时角色",
        code: "temp_role",
    })
    .await?;

    rbac::grant_roles(&user, &[role.id], laravel::now().plus(30.days()).into()).await?;

    app.get(format!("/admin/users/{}", user.id))
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Admin/Users/Show")
        .has("user.roles.0.join.expires_at");

    Ok(())
}
