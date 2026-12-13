mod support;

use app::models::{AuditLog, User};
use laravel::db;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn disabling_a_user_blocks_existing_sessions(app: Application) -> laravel::Result<()> {
    let admin = support::admin().await?;
    let user = User::factory().create().await?;

    app.put(format!("/admin/users/{}/status", user.id))
        .acting_as(&admin)
        .form([("active", "0")])
        .await
        .assert_redirect();

    app.assert_database_has("users", json!({ "id": user.id, "is_active": false }))
        .await;
    app.assert_database_has("audit_logs", json!({ "action": "users.toggle_status" }))
        .await;

    let disabled_user = User::find_or_fail(user.id).await?;

    app.get("/dashboard").acting_as(&disabled_user).await.assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn the_last_super_admin_cannot_be_disabled(app: Application) -> laravel::Result<()> {
    let admin = support::admin().await?;

    app.put(format!("/admin/users/{}/status", admin.id))
        .acting_as(&admin)
        .form([("active", "0")])
        .await
        .assert_forbidden();

    app.assert_database_has("users", json!({ "id": admin.id, "is_active": true }))
        .await;

    Ok(())
}

#[laravel::test]
async fn bulk_user_actions_are_audited(app: Application) -> laravel::Result<()> {
    let admin = support::admin().await?;
    let first = User::factory().create().await?;
    let second = User::factory().create().await?;
    let first_id = first.id.to_string();
    let second_id = second.id.to_string();

    app.post("/admin/users/bulk")
        .acting_as(&admin)
        .form([
            ("ids[]", first_id.as_str()),
            ("ids[]", second_id.as_str()),
            ("action", "disable"),
        ])
        .await
        .assert_redirect();

    app.assert_database_has("users", json!({ "id": first.id, "is_active": false }))
        .await;
    app.assert_database_has("users", json!({ "id": second.id, "is_active": false }))
        .await;
    app.assert_database_has("audit_logs", json!({ "action": "users.bulk" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn admins_can_reset_passwords_without_logging_them(app: Application) -> laravel::Result<()> {
    let admin = support::admin().await?;
    let user = create!(User::factory() { password: "secret123" }).await?;

    app.put(format!("/admin/users/{}/password", user.id))
        .acting_as(&admin)
        .form([("password", "newsecret123"), ("password_confirmation", "newsecret123")])
        .await
        .assert_redirect();

    let saved = User::find_or_fail(user.id).await?;
    assert!(laravel::hash::check("newsecret123", &saved.password).await);
    assert!(!laravel::hash::check("secret123", &saved.password).await);

    app.post("/login")
        .form([("login", user.email.as_str()), ("password", "secret123")])
        .await
        .assert_invalid(&["login"]);

    app.post("/login")
        .form([("login", user.email.as_str()), ("password", "newsecret123")])
        .await
        .assert_redirect_to("/dashboard")
        .assert_authenticated_as(&saved);

    let log = AuditLog::first_where(AuditLog::action.eq("users.reset_password"))
        .await?
        .expect("password reset audit log");

    assert!(!log.description.contains("newsecret123"));
    assert!(!log.description.contains("secret123"));

    Ok(())
}

#[laravel::test]
async fn a_failed_role_change_rolls_back_the_user_update(app: Application) -> laravel::Result<()> {
    let admin = support::admin().await?;
    let original_name = admin.name.clone();

    // 更新最后一个超级管理员并同时移除其 super_admin 角色会在事务内失败;
    // 前面已经执行的姓名修改必须随之回滚。
    app.put(format!("/admin/users/{}", admin.id))
        .acting_as(&admin)
        .form([
            ("name", "被回滚的名字"),
            ("email", admin.email.as_str()),
            ("username", "rollback_test"),
            ("is_active", "1"),
        ])
        .await
        .assert_forbidden();

    app.assert_database_has("users", json!({ "id": admin.id, "name": original_name.as_str() }))
        .await;

    Ok(())
}

#[laravel::test]
async fn admins_can_see_online_status_and_kick_users(app: Application) -> laravel::Result<()> {
    let admin = support::admin().await?;
    let user = User::factory().create().await?;

    // 给该用户造一条活跃的数据库会话。
    let session_id = format!("test_session_{}", user.id);
    let user_id = user.id;
    let last_activity = laravel::now().timestamp();
    db::query!(
        "INSERT INTO sessions (id, user_id, payload, last_activity) VALUES ({session_id}, {user_id}, '', {last_activity})"
    )
    .insert()
    .await?;

    // 在线状态应包含该用户。
    app.get("/admin/users")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Admin/Users/Index")
        .has("onlineUserIds");

    // 踢下线后,该会话应被删除并记录审计日志。
    app.delete(format!("/admin/users/{}/sessions", user.id))
        .acting_as(&admin)
        .await
        .assert_redirect();

    app.assert_database_missing("sessions", json!({ "id": session_id }))
        .await;
    app.assert_database_has("audit_logs", json!({ "action": "users.kick" }))
        .await;

    Ok(())
}
