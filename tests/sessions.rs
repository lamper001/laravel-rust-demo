use app::models::User;
use laravel::model::create;
use laravel::rate_limit::TooManyAttempts;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_can_view_the_login_page(app: Application) {
    app.get("/login").await.assert_inertia().component("Auth/Login");
}

#[laravel::test]
async fn login_requires_a_login_and_password(app: Application) {
    app.post("/login")
        .from("/login")
        .form([("login", ""), ("password", "")])
        .await
        .assert_redirect_back_with_errors(&["login", "password"])
        .assert_invalid_messages(&[("login", "请输入邮箱或用户名。"), ("password", "请输入密码。")])
        .assert_guest();
}

#[laravel::test]
async fn login_rejects_invalid_credentials_with_a_chinese_message(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "secret123" }).await?;

    app.post("/login")
        .from("/login")
        .form([("login", user.email.as_str()), ("password", "wrong-password")])
        .await
        .assert_redirect_back_with_errors(&["login"])
        .assert_invalid_messages(&[("login", "账号或密码错误。")])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn users_can_log_in(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "secret123" }).await?;

    let response = app
        .post("/login")
        .form([("login", user.email.as_str()), ("password", "secret123")])
        .await;

    response.assert_redirect_to("/dashboard").assert_authenticated_as(&user);

    app.get("/dashboard").with_cookies_from(&response).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn users_can_log_in_with_their_username(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { username: "jane_doe", password: "secret123" }).await?;

    let response = app
        .post("/login")
        .form([("login", "jane_doe"), ("password", "secret123")])
        .await;

    response.assert_redirect_to("/dashboard").assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn login_returns_users_to_their_intended_page(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "secret123" }).await?;
    let guest = app.get("/dashboard?tab=profile").await;

    guest.assert_redirect_to("/login");

    app.post("/login")
        .with_cookies_from(&guest)
        .form([("login", user.email.as_str()), ("password", "secret123")])
        .await
        .assert_redirect_to("/dashboard?tab=profile");

    Ok(())
}

#[laravel::test]
async fn users_can_log_in_with_remember_me(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "secret123" }).await?;

    app.post("/login")
        .form([
            ("login", user.email.as_str()),
            ("password", "secret123"),
            ("remember", "1"),
        ])
        .await
        .assert_redirect_to("/dashboard")
        .assert_authenticated_as(&user)
        .assert_cookie_present("remember_web");

    Ok(())
}

#[laravel::test]
async fn login_is_throttled_after_five_failed_attempts(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "secret123" }).await?;

    for _ in 0..5 {
        app.post("/login")
            .form([("login", user.email.as_str()), ("password", "wrong-password")])
            .await
            .assert_invalid(&["login"])
            .assert_guest();
    }

    app.post("/login")
        .form([("login", user.email.as_str()), ("password", "secret123")])
        .await
        .assert_status(429)
        .assert_header("x-ratelimit-remaining", "0")
        .assert_error::<TooManyAttempts>();

    app.travel(2.minutes());

    app.post("/login")
        .form([("login", user.email.as_str()), ("password", "secret123")])
        .await
        .assert_redirect_to("/dashboard")
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn authenticated_users_are_redirected_from_login(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/login")
        .acting_as(&user)
        .await
        .assert_redirect_to("/dashboard");

    Ok(())
}
