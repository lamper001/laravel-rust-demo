use std::collections::HashMap;

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::time::Timestamp;
use serde::Serialize;
use serde_json::json;

use crate::models::{
    AuditLog, LoginLog, Menu, Permission, Role, RoleApplication, TaskStatus, User, WorkflowInstance, WorkflowTask,
};

#[derive(Serialize)]
pub struct DashboardTask {
    pub id: i64,
    pub title: String,
    pub application_id: i64,
    pub created_at: Timestamp,
}

#[laravel::auth::page(home)]
pub async fn show(Authenticated(actor): Authenticated<User>) -> laravel::Result<Page> {
    let users = User::query().filter(User::not_deleted()).count().await?;
    let roles = Role::query().filter(Role::not_deleted()).count().await?;
    let permissions = Permission::query().filter(Permission::not_deleted()).count().await?;
    let menus = Menu::query().filter(Menu::not_deleted()).count().await?;

    let stats = json!({ "users": users, "roles": roles, "permissions": permissions, "menus": menus });
    // 非超级管理员只看自己的日志。
    let recent_audit_logs: Vec<AuditLog> = AuditLog::query()
        .filter((!actor.is_super_admin).then(|| AuditLog::user_id.eq(actor.id)))
        .order_by(AuditLog::created_at.desc())
        .limit(5)
        .get()
        .await?;
    let recent_login_logs: Vec<LoginLog> = LoginLog::query()
        .filter((!actor.is_super_admin).then(|| LoginLog::user_id.eq(actor.id)))
        .order_by(LoginLog::created_at.desc())
        .limit(5)
        .get()
        .await?;

    let my_applications: Vec<RoleApplication> = RoleApplication::query()
        .filter(RoleApplication::applicant_id.eq(actor.id) & RoleApplication::not_deleted())
        .order_by(RoleApplication::id.desc())
        .limit(5)
        .get()
        .await?;

    let pending_tasks: Vec<WorkflowTask> = WorkflowTask::query()
        .filter(WorkflowTask::assignee_id.eq(actor.id) & WorkflowTask::status.eq(TaskStatus::Pending))
        .order_by(WorkflowTask::id.desc())
        .limit(5)
        .get()
        .await?;

    let instance_ids: Vec<i64> = pending_tasks.iter().map(|task| task.workflow_instance_id).collect();
    let instances: Vec<WorkflowInstance> = WorkflowInstance::query()
        .filter(WorkflowInstance::id.is_in(&instance_ids))
        .get()
        .await?;
    let context: HashMap<i64, (String, i64)> = instances
        .into_iter()
        .map(|instance| (instance.id, (instance.title, instance.subject_id)))
        .collect();

    let my_pending_tasks: Vec<DashboardTask> = pending_tasks
        .into_iter()
        .map(|task| {
            let (title, application_id) = context
                .get(&task.workflow_instance_id)
                .cloned()
                .unwrap_or_else(|| ("权限申请".to_owned(), 0));
            DashboardTask {
                id: task.id,
                title,
                application_id,
                created_at: task.created_at,
            }
        })
        .collect();

    Ok(inertia::render(
        "Dashboard",
        props! {
            stats,
            recentAuditLogs => recent_audit_logs,
            recentLoginLogs => recent_login_logs,
            myApplications => my_applications,
            myPendingTasks => my_pending_tasks,
        },
    ))
}
