use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::actions::audit;
use crate::models::{FailedJob, FailedJobPolicy, User};

#[laravel::query]
#[derive(Serialize)]
pub struct Filters {
    #[validate(max_length(100))]
    pub search: Option<String>,
    #[default = 1]
    #[validate(min_value(1))]
    pub page: u32,
}

pub async fn index(Authenticated(actor): Authenticated<User>, Query(filters): Query<Filters>) -> laravel::Result<Page> {
    actor.authorize(FailedJobPolicy::view_any, ()).await?;

    let search = filters
        .search
        .as_ref()
        .map(|term| FailedJob::queue.contains(term) | FailedJob::connection.contains(term));
    let jobs = FailedJob::query()
        .filter(search)
        .order_by(FailedJob::failed_at.desc())
        .order_by(FailedJob::id.desc())
        .paginate(15)
        .await?
        .appends(&filters);

    Ok(inertia::render("Admin/FailedJobs/Index", props! { jobs, filters }))
}

pub async fn show(Authenticated(actor): Authenticated<User>, failed_job: FailedJob) -> laravel::Result<Page> {
    actor.authorize(FailedJobPolicy::view, &failed_job).await?;

    Ok(inertia::render("Admin/FailedJobs/Show", props! { job => failed_job }))
}

pub async fn destroy(
    Authenticated(actor): Authenticated<User>,
    failed_job: FailedJob,
    request: Request,
) -> laravel::Result<Redirect> {
    actor.authorize(FailedJobPolicy::delete, &failed_job).await?;

    db::transaction(async move |_| {
        let description = format!("删除失败任务 #{}", failed_job.id);
        let job_id = failed_job.id.to_string();
        failed_job.delete().await?;

        audit::record(
            &actor,
            "failed_jobs.delete",
            Some("FailedJob"),
            Some(job_id),
            description,
            &request,
        )
        .await?;

        Ok(())
    })
    .await?;

    inertia::flash("toast", "失败任务删除成功。")?;

    Ok(Redirect::back())
}
