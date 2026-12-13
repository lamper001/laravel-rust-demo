use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::console::{run_task, scheduled_tasks};
use crate::models::User;

pub async fn index(_actor: Authenticated<User>) -> Page {
    let tasks = scheduled_tasks();

    inertia::render("Admin/ScheduledTasks/Index", props! { tasks })
}

pub async fn run(_actor: Authenticated<User>, Params(task): Params<String>) -> laravel::Result<Redirect> {
    match run_task(&task).await {
        Some(Ok(message)) => {
            inertia::flash("toast", format!("任务执行成功: {message}"))?;
        }
        Some(Err(error)) => {
            inertia::flash("toast", format!("任务执行失败: {error}"))?;
        }
        None => {
            inertia::flash("toast", "未知任务。")?;
        }
    }

    Ok(Redirect::back())
}
