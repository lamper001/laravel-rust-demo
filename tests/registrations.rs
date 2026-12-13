use app::models::User;
use laravel::rate_limit::TooManyAttempts;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_can_view_the_registration_page(app: Application) {
    app.get("/register").await.assert_inertia().component("Auth/Register");
}

#[laravel::test]
async fn registration_requires_valid_fields(app: Application) {
    app.post("/register")
        .from("/register")
        .form([
            ("name", ""),
            ("email", ""),
            ("username", ""),
            ("password", ""),
            ("password_confirmation", ""),
        ])
        .await
        .assert_redirect_back_with_errors(&["name", "email", "username", "password"])
        .assert_invalid_messages(&[
            ("name", "请输入姓名。"),
            ("email", "请输入邮箱地址。"),
            ("username", "请输入用户名。"),
            ("password", "请输入密码。"),
        ]);

    app.post("/register")
        .from("/register")
        .form([
            ("name", "测试用户"),
            ("email", "not-an-email"),
            ("username", "tester"),
            ("password", "secret123"),
            ("password_confirmation", "secret123"),
        ])
        .await
        .assert_invalid(&["email"])
        .assert_invalid_messages(&[("email", "请输入有效的邮箱地址。")]);

    app.post("/register")
        .form([
            ("name", "测试用户"),
            ("email", "mismatch@example.com"),
            ("username", "tester"),
            ("password", "secret123"),
            ("password_confirmation", "another123"),
        ])
        .await
        .assert_invalid(&["password"])
        .assert_invalid_messages(&[("password", "两次输入的密码不一致。")]);
}

#[laravel::test]
async fn registration_rejects_duplicate_emails(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let email = user.email.to_uppercase();

    app.post("/register")
        .form([
            ("name", "测试用户"),
            ("email", email.as_str()),
            ("username", "tester"),
            ("password", "secret123"),
            ("password_confirmation", "secret123"),
        ])
        .await
        .assert_invalid(&["email"])
        .assert_invalid_messages(&[("email", "该邮箱已被注册。")]);

    Ok(())
}

#[laravel::test]
async fn registered_users_are_inactive_until_an_admin_enables_them(app: Application) -> laravel::Result<()> {
    let response = app
        .post("/register")
        .form([
            ("name", "测试用户"),
            ("email", "NewUser@Example.com"),
            ("username", "New_User"),
            ("password", "secret123"),
            ("password_confirmation", "secret123"),
        ])
        .await;

    response.assert_redirect_to("/login").assert_guest();

    app.assert_database_has(
        "users",
        json!({ "name": "测试用户", "email": "newuser@example.com", "username": "new_user", "is_active": false }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn authenticated_users_are_redirected_from_registration(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/register")
        .acting_as(&user)
        .await
        .assert_redirect_to("/dashboard");

    Ok(())
}

#[laravel::test]
async fn registration_is_throttled(app: Application) {
    for _ in 0..5 {
        app.post("/register")
            .form([("name", ""), ("email", ""), ("username", ""), ("password", "")])
            .await
            .assert_invalid(&["name", "email", "username", "password"]);
    }

    app.post("/register")
        .form([("name", ""), ("email", ""), ("password", "")])
        .await
        .assert_status(429)
        .assert_header("x-ratelimit-remaining", "0")
        .assert_error::<TooManyAttempts>();
}
