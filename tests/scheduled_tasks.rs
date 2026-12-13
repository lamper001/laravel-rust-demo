mod support;

use laravel::testing::prelude::*;

#[laravel::test]
async fn admins_can_view_scheduled_tasks(app: Application) -> laravel::Result<()> {
    let admin = support::admin().await?;

    app.get("/admin/scheduled-tasks")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Admin/ScheduledTasks/Index")
        .has("tasks");

    Ok(())
}

#[laravel::test]
async fn scheduled_tasks_require_permission(app: Application) -> laravel::Result<()> {
    let limited = support::user_with_permissions(&["users.view"]).await?;

    app.get("/admin/scheduled-tasks")
        .acting_as(&limited)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn admins_can_run_a_scheduled_task(app: Application) -> laravel::Result<()> {
    let admin = support::admin().await?;

    app.post("/admin/scheduled-tasks/inspire/run")
        .acting_as(&admin)
        .await
        .assert_redirect();

    Ok(())
}
