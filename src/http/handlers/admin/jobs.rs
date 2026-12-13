use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::actions::audit;
use crate::models::{Job, JobPolicy, User};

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
    actor.authorize(JobPolicy::view_any, ()).await?;

    let search = filters.search.as_ref().map(|term| Job::queue.contains(term));
    let jobs = Job::query()
        .filter(search)
        .order_by(Job::created_at.desc())
        .order_by(Job::id.desc())
        .paginate(15)
        .await?
        .appends(&filters);

    Ok(inertia::render("Admin/Jobs/Index", props! { jobs, filters }))
}

pub async fn show(Authenticated(actor): Authenticated<User>, job: Job) -> laravel::Result<Page> {
    actor.authorize(JobPolicy::view, &job).await?;

    Ok(inertia::render("Admin/Jobs/Show", props! { job }))
}

pub async fn destroy(
    Authenticated(actor): Authenticated<User>,
    job: Job,
    request: Request,
) -> laravel::Result<Redirect> {
    actor.authorize(JobPolicy::delete, &job).await?;

    db::transaction(async move |_| {
        let description = format!("删除任务 #{}", job.id);
        let job_id = job.id.to_string();
        job.delete().await?;

        audit::record(&actor, "jobs.delete", Some("Job"), Some(job_id), description, &request).await?;

        Ok(())
    })
    .await?;

    inertia::flash("toast", "任务删除成功。")?;

    Ok(Redirect::back())
}
