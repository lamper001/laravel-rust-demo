mod support;

use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_are_redirected_from_admin(app: Application) {
    app.get("/dashboard").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn ordinary_users_cannot_access_admin(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/dashboard").acting_as(&user).await.assert_ok();
    app.get("/admin/users").acting_as(&user).await.assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn disabled_super_admins_cannot_access_admin(app: Application) -> laravel::Result<()> {
    let admin = support::disabled_admin().await?;

    app.get("/dashboard").acting_as(&admin).await.assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn permissions_are_checked_per_route(app: Application) -> laravel::Result<()> {
    let limited = support::user_with_permissions(&["users.view"]).await?;

    app.get("/admin/users")
        .acting_as(&limited)
        .await
        .assert_inertia()
        .component("Admin/Users/Index");

    app.get("/admin/users/create")
        .acting_as(&limited)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn super_admins_receive_shared_permissions_and_menus(app: Application) -> laravel::Result<()> {
    let admin = support::admin().await?;

    app.get("/dashboard")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Dashboard")
        .has("auth.permissions")
        .has("auth.menus")
        .equals("auth.user.name", admin.name.as_str())
        .missing("auth.user.password");

    Ok(())
}

#[laravel::test]
async fn public_registration_does_not_grant_admin_access(app: Application) -> laravel::Result<()> {
    let response = app
        .post("/register")
        .form([
            ("name", "公开用户"),
            ("email", "public@example.com"),
            ("username", "public_user"),
            ("password", "secret123"),
            ("password_confirmation", "secret123"),
        ])
        .await;

    app.get("/dashboard")
        .with_cookies_from(&response)
        .await
        .assert_redirect_to("/login");

    let user = User::first_where(User::email.eq("public@example.com"))
        .await?
        .expect("registered user");

    assert!(!user.is_super_admin);

    Ok(())
}
