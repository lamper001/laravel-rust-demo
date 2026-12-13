mod support;

use laravel::db;
use laravel::testing::prelude::*;

#[laravel::test]
async fn admins_can_view_cache_page(app: Application) -> laravel::Result<()> {
    let admin = support::admin().await?;

    app.get("/admin/cache")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Admin/Cache/Index")
        .has("stores")
        .has("entries")
        .has("filters");

    Ok(())
}

#[laravel::test]
async fn cache_requires_permission(app: Application) -> laravel::Result<()> {
    let limited = support::user_with_permissions(&["users.view"]).await?;

    app.get("/admin/cache").acting_as(&limited).await.assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn admins_can_clear_cache(app: Application) -> laravel::Result<()> {
    let admin = support::admin().await?;

    app.post("/admin/cache/database/clear")
        .acting_as(&admin)
        .await
        .assert_redirect();

    Ok(())
}

#[laravel::test]
async fn admins_can_delete_a_cache_key(app: Application) -> laravel::Result<()> {
    let admin = support::admin().await?;

    db::query!(
        "INSERT INTO cache (`key`, `value`, expiration) VALUES ('cache_test_key', 'cache_test_value', '2099-12-31 00:00:00')"
    )
    .statement()
    .await?;

    app.post("/admin/cache/keys/delete")
        .acting_as(&admin)
        .form([("key", "cache_test_key")])
        .await
        .assert_redirect();

    app.assert_database_missing("cache", json!({ "key": "cache_test_key" }))
        .await;

    Ok(())
}
