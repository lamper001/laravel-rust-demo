mod inspire;

use laravel::foundation::Inspiring;
use laravel::schedule::{self, Schedule};
use serde::Serialize;

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
    schedule.call(revoke_expired_roles).hourly();
}

pub async fn revoke_expired_roles() -> laravel::Result<()> {
    let count = crate::actions::rbac::revoke_expired_roles().await?;
    tracing::info!(count, "回收过期角色授权");

    Ok(())
}

/// 后台「定时任务」页展示的清单,需与上方 `schedule` 定义保持一致。
#[derive(Serialize)]
pub struct ScheduledTask {
    pub name: String,
    pub description: String,
    pub expression: String,
}

pub fn scheduled_tasks() -> Vec<ScheduledTask> {
    vec![
        ScheduledTask {
            name: "inspire".to_owned(),
            description: "展示励志语录".to_owned(),
            expression: "0 * * * *".to_owned(),
        },
        ScheduledTask {
            name: "approval:revoke_expired".to_owned(),
            description: "回收过期角色授权".to_owned(),
            expression: "0 * * * *".to_owned(),
        },
    ]
}

/// 立即运行一个定时任务,返回其输出消息;`None` 表示未知任务。
pub async fn run_task(name: &str) -> Option<laravel::Result<String>> {
    match name {
        "inspire" => Some(inspire().await),
        "approval:revoke_expired" => Some(revoke_expired().await),
        _ => None,
    }
}

async fn inspire() -> laravel::Result<String> {
    let inspiring = laravel::resolve::<Inspiring>().await?;

    Ok(inspiring.quote().to_owned())
}

async fn revoke_expired() -> laravel::Result<String> {
    let count = crate::actions::rbac::revoke_expired_roles().await?;

    Ok(format!("已回收 {count} 条过期授权"))
}
