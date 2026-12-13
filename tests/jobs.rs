mod support;

use app::models::{FailedJob, Job};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn admins_can_view_and_delete_jobs(app: Application) -> laravel::Result<()> {
    let admin = support::admin().await?;

    let job = create!(Job {
        queue: "default",
        payload: r#"{"job":"TestJob"}"#,
        available_at: laravel::now(),
    })
    .await?;

    app.get("/admin/jobs")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Admin/Jobs/Index")
        .has("jobs.data");

    app.get(format!("/admin/jobs/{}", job.id))
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Admin/Jobs/Show");

    app.delete(format!("/admin/jobs/{}", job.id))
        .acting_as(&admin)
        .await
        .assert_redirect();

    app.assert_database_missing("jobs", json!({ "id": job.id })).await;

    Ok(())
}

#[laravel::test]
async fn jobs_require_permission(app: Application) -> laravel::Result<()> {
    let limited = support::user_with_permissions(&["users.view"]).await?;

    app.get("/admin/jobs").acting_as(&limited).await.assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn admins_can_view_and_delete_failed_jobs(app: Application) -> laravel::Result<()> {
    let admin = support::admin().await?;

    let failed = create!(FailedJob {
        job_id: "job-123",
        connection: "database",
        queue: "default",
        payload: "{}",
        error: "boom",
        failed_at: laravel::now(),
    })
    .await?;

    app.get("/admin/jobs/failed")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Admin/FailedJobs/Index")
        .has("jobs.data");

    app.get(format!("/admin/jobs/failed/{}", failed.id))
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Admin/FailedJobs/Show");

    app.delete(format!("/admin/jobs/failed/{}", failed.id))
        .acting_as(&admin)
        .await
        .assert_redirect();

    app.assert_database_missing("failed_jobs", json!({ "id": failed.id }))
        .await;

    Ok(())
}
