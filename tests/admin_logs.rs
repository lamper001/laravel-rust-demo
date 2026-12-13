mod support;

use app::models::{AuditLog, EnumGroup, EnumValue, LoginLog, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn login_attempts_and_logout_are_logged(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "secret123" }).await?;

    app.post("/login")
        .form([("login", user.email.as_str()), ("password", "wrong-password")])
        .await
        .assert_invalid(&["login"]);

    app.assert_database_has(
        "login_logs",
        json!({ "email": user.email, "event": "failed", "successful": false }),
    )
    .await;

    let login = app
        .post("/login")
        .form([("login", user.email.as_str()), ("password", "secret123")])
        .await;

    login.assert_redirect_to("/dashboard").assert_authenticated_as(&user);

    app.assert_database_has(
        "login_logs",
        json!({ "user_id": user.id, "event": "login", "successful": true }),
    )
    .await;

    app.post("/logout")
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/")
        .assert_guest();

    app.assert_database_has(
        "login_logs",
        json!({ "user_id": user.id, "event": "logout", "successful": true }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn disabled_account_logins_are_logged(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "secret123" }).await?;
    let admin = support::admin().await?;

    app.put(format!("/admin/users/{}/status", user.id))
        .acting_as(&admin)
        .form([("active", "0")])
        .await
        .assert_redirect();

    app.post("/login")
        .form([("login", user.email.as_str()), ("password", "secret123")])
        .await
        .assert_invalid(&["login"])
        .assert_invalid_messages(&[("login", "账号已被禁用")]);

    app.assert_database_has(
        "login_logs",
        json!({ "user_id": user.id, "event": "failed", "successful": false }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn log_pages_require_their_permissions(app: Application) -> laravel::Result<()> {
    let admin = support::admin().await?;
    let audit_log = AuditLog::factory().create().await?;
    let login_log = LoginLog::factory().create().await?;
    let limited = support::user_with_permissions(&["audit_logs.view"]).await?;

    app.get("/admin/audit-logs")
        .acting_as(&limited)
        .await
        .assert_inertia()
        .component("Admin/AuditLogs/Index");

    app.get("/admin/login-logs")
        .acting_as(&limited)
        .await
        .assert_forbidden();

    app.get(format!("/admin/audit-logs/{}", audit_log.id))
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Admin/AuditLogs/Show");

    app.get(format!("/admin/login-logs/{}", login_log.id))
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Admin/LoginLogs/Show");

    Ok(())
}

#[laravel::test]
async fn login_logs_index_exposes_login_event_options(app: Application) -> laravel::Result<()> {
    let admin = support::admin().await?;
    let group = create!(EnumGroup {
        code: "login_event",
        name: "登录事件",
        is_system: true,
    })
    .await?;
    create!(EnumValue {
        group_id: group.id,
        code: "login",
        label: "登录成功",
        sort_order: 0,
        is_enabled: true,
    })
    .await?;

    app.get("/admin/login-logs")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Admin/LoginLogs/Index")
        .satisfies("eventOptions", |options: serde_json::Value| {
            options.to_string().contains("登录成功")
        });

    Ok(())
}
