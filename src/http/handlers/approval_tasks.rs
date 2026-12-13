use std::collections::HashMap;

use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::ValidRequest;
use serde::Serialize;

use crate::actions::{approval, rbac};
use crate::http::handlers::user_options::available_users;
use crate::models::{InstanceStatus, RoleApplication, TaskStatus, User, WorkflowInstance, WorkflowTask};

#[derive(Serialize)]
pub struct ApprovalTaskView {
    pub id: i64,
    pub status: TaskStatus,
    pub comment: Option<String>,
    pub acted_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub application_id: i64,
    pub title: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct DecideTask {
    pub comment: Option<String>,
}

pub async fn index(Authenticated(actor): Authenticated<User>) -> laravel::Result<Page> {
    ensure_approver(&actor).await?;

    let pending_tasks = WorkflowTask::query()
        .filter(WorkflowTask::assignee_id.eq(actor.id) & WorkflowTask::status.eq(TaskStatus::Pending))
        .order_by(WorkflowTask::id.desc())
        .get()
        .await?;

    let acted_tasks = WorkflowTask::query()
        .filter(WorkflowTask::assignee_id.eq(actor.id) & WorkflowTask::status.ne(TaskStatus::Pending))
        .order_by(WorkflowTask::id.desc())
        .limit(50)
        .get()
        .await?;

    let instance_ids: Vec<i64> = pending_tasks
        .iter()
        .chain(acted_tasks.iter())
        .map(|task| task.workflow_instance_id)
        .collect();

    let instances: Vec<WorkflowInstance> = WorkflowInstance::query()
        .filter(WorkflowInstance::id.is_in(&instance_ids))
        .get()
        .await?;

    let context: HashMap<i64, (String, i64)> = instances
        .into_iter()
        .map(|instance| (instance.id, (instance.title, instance.subject_id)))
        .collect();

    let to_view = |task: WorkflowTask| {
        let (title, application_id) = context
            .get(&task.workflow_instance_id)
            .cloned()
            .unwrap_or_else(|| ("权限申请".to_owned(), 0));

        ApprovalTaskView {
            id: task.id,
            status: task.status,
            comment: task.comment,
            acted_at: task.acted_at,
            created_at: task.created_at,
            application_id,
            title,
        }
    };

    let pending: Vec<ApprovalTaskView> = pending_tasks.into_iter().map(to_view).collect();
    let acted: Vec<ApprovalTaskView> = acted_tasks.into_iter().map(to_view).collect();

    let users = available_users().await?;

    Ok(inertia::render("ApprovalTasks/Index", props! { pending, acted, users }))
}

pub async fn approve(
    Authenticated(actor): Authenticated<User>,
    task: WorkflowTask,
    form: ValidRequest<DecideTask>,
) -> laravel::Result<Redirect> {
    ensure_owner(&actor, &task).await?;

    let outcome = db::transaction(async |_| {
        let outcome = approval::approve(&task, actor.id, form.comment.clone()).await?;

        if matches!(outcome, approval::ApproveOutcome::Completed) {
            grant_for_instance(&task).await?;
        }

        Ok(outcome)
    })
    .await?;

    let message = match outcome {
        approval::ApproveOutcome::Completed => "已同意，授权已生效。",
        approval::ApproveOutcome::NodeAdvanced => "已同意，已流转到下一节点。",
        approval::ApproveOutcome::AwaitingOthers => "已同意，等待其它审批人审批。",
        approval::ApproveOutcome::AlreadyHandled => "该待办已被处理。",
    };
    inertia::flash("toast", message)?;

    Ok(Redirect::back())
}

pub async fn reject(
    Authenticated(actor): Authenticated<User>,
    task: WorkflowTask,
    form: ValidRequest<DecideTask>,
) -> laravel::Result<Redirect> {
    ensure_owner(&actor, &task).await?;

    db::transaction(async |_| {
        approval::reject(&task, actor.id, form.comment.clone()).await?;

        update!(RoleApplication::query()
            .filter(RoleApplication::workflow_instance_id.eq(task.workflow_instance_id))
        {
            status: InstanceStatus::Rejected,
        })
        .await?;

        Ok(())
    })
    .await?;

    inertia::flash("toast", "已驳回。")?;

    Ok(Redirect::back())
}

#[laravel::input]
#[validate(authenticated)]
pub struct TransferTask {
    #[validate(required, min_items(1))]
    pub to_user_ids: Vec<i64>,
}

pub async fn transfer(
    Authenticated(actor): Authenticated<User>,
    task: WorkflowTask,
    form: ValidRequest<TransferTask>,
) -> laravel::Result<Redirect> {
    ensure_owner(&actor, &task).await?;

    let count = User::query()
        .filter(User::id.is_in(&form.to_user_ids) & User::is_active.eq(true) & User::not_deleted())
        .count()
        .await?;
    if count != form.to_user_ids.len() as u64 {
        laravel::abort!(422, "包含不存在或已禁用的用户。");
    }

    approval::transfer(&task, actor.id, &form.to_user_ids).await?;

    inertia::flash("toast", "已转交。")?;

    Ok(Redirect::back())
}

#[laravel::input]
#[validate(authenticated)]
pub struct AddSigners {
    #[validate(required, min_items(1))]
    pub user_ids: Vec<i64>,
}

pub async fn add_signers(
    Authenticated(actor): Authenticated<User>,
    task: WorkflowTask,
    form: ValidRequest<AddSigners>,
) -> laravel::Result<Redirect> {
    ensure_owner(&actor, &task).await?;

    let count = User::query()
        .filter(User::id.is_in(&form.user_ids) & User::is_active.eq(true) & User::not_deleted())
        .count()
        .await?;
    if count != form.user_ids.len() as u64 {
        laravel::abort!(422, "包含不存在或已禁用的用户。");
    }

    approval::add_signers(&task, actor.id, &form.user_ids).await?;

    inertia::flash("toast", "已加签。")?;

    Ok(Redirect::back())
}

async fn ensure_owner(actor: &User, task: &WorkflowTask) -> laravel::Result<()> {
    if task.assignee_id != actor.id {
        laravel::abort!(403, "只能处理自己的待办。");
    }

    ensure_approver(actor).await?;

    Ok(())
}

async fn ensure_approver(actor: &User) -> laravel::Result<()> {
    if !actor.has_permission("approvals.approve").await? {
        laravel::abort!(403, "没有审批权限。");
    }

    Ok(())
}

async fn grant_for_instance(task: &WorkflowTask) -> laravel::Result<()> {
    let Some(application) = RoleApplication::first_where(
        RoleApplication::workflow_instance_id.eq(task.workflow_instance_id) & RoleApplication::not_deleted(),
    )
    .await?
    else {
        laravel::abort!(500, "找不到关联的权限申请。");
    };

    let role_ids: Vec<i64> = serde_json::from_value(application.role_ids.clone()).unwrap_or_default();
    if role_ids.is_empty() {
        laravel::abort!(500, "申请未包含任何角色。");
    }

    let applicant = User::find_or_fail(application.applicant_id).await?;
    rbac::grant_roles(&applicant, &role_ids, application.expires_at).await?;

    update!(RoleApplication::query().filter(RoleApplication::id.eq(application.id)) {
        status: InstanceStatus::Approved,
    })
    .await?;

    Ok(())
}
