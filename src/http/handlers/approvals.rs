use std::collections::{HashMap, HashSet};

use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::{Timestamp, ToSpan};
use laravel::validation::ValidRequest;
use serde::Serialize;

use crate::actions::approval;
use crate::http::handlers::user_options::available_users;
use crate::models::{
    Duration, InstanceStatus, Membership, Permission, Role, RoleApplication, TaskStatus, User, WorkflowDefinition,
    WorkflowInstance, WorkflowNode, WorkflowRecord, WorkflowTask,
};

#[laravel::input]
#[validate(authenticated)]
pub struct StoreApplication {
    #[validate(required, min_items(1))]
    pub role_ids: Vec<i64>,
    pub duration: Duration,
    #[validate(required, max_length(500))]
    pub reason: String,
}

#[derive(Serialize)]
pub struct RecordView {
    pub id: i64,
    pub operator_name: String,
    pub action: String,
    pub comment: Option<String>,
    pub created_at: Timestamp,
}

#[derive(Serialize)]
pub struct PendingNodeView {
    pub name: String,
    pub assignees: Vec<String>,
}

#[derive(Serialize, Clone, Copy)]
#[serde(rename_all = "snake_case")]
pub enum NodeStatus {
    Done,
    Current,
    Pending,
    Rejected,
}

#[derive(Serialize)]
pub struct NodeProgressView {
    pub id: i64,
    pub name: String,
    pub status: NodeStatus,
    pub records: Vec<RecordView>,
    pub assignees: Vec<String>,
}

pub async fn index(Authenticated(actor): Authenticated<User>) -> laravel::Result<Page> {
    let applications = RoleApplication::query()
        .filter(RoleApplication::applicant_id.eq(actor.id) & RoleApplication::not_deleted())
        .order_by(RoleApplication::id.desc())
        .paginate(15)
        .await?;

    Ok(inertia::render("Approvals/Index", props! { applications }))
}

pub async fn create(Authenticated(actor): Authenticated<User>) -> laravel::Result<Page> {
    let roles = applicable_roles(&actor).await?;
    let permissions: Vec<Permission> = Permission::query()
        .filter(Permission::not_deleted())
        .order_by(Permission::id)
        .get()
        .await?;

    Ok(inertia::render("Approvals/Create", props! { roles, permissions }))
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    form: ValidRequest<StoreApplication>,
) -> laravel::Result<Redirect> {
    let mut role_ids = form.role_ids.clone();
    role_ids.sort_unstable();
    role_ids.dedup();

    let roles: Vec<Role> = Role::query()
        .filter(Role::id.is_in(&role_ids) & Role::not_deleted())
        .get()
        .await?;

    if roles.len() != role_ids.len() {
        laravel::abort!(422, "包含不存在的角色。");
    }
    if roles.iter().any(|role| role.is_system) {
        laravel::abort!(422, "系统角色不可申请。");
    }

    let held = held_role_ids(&actor).await?;
    if role_ids.iter().any(|id| held.contains(id)) {
        laravel::abort!(422, "不能申请已拥有的角色。");
    }

    let default_definition = WorkflowDefinition::first_where(
        WorkflowDefinition::code.eq("role_application_default") & WorkflowDefinition::not_deleted(),
    )
    .await?;

    let mut groups: HashMap<i64, Vec<i64>> = HashMap::new();
    for role in &roles {
        let Some(workflow_id) = role
            .approval_workflow_id
            .or_else(|| default_definition.as_ref().map(|definition| definition.id))
        else {
            laravel::abort!(500, "角色未配置审批流程。");
        };
        groups.entry(workflow_id).or_default().push(role.id);
    }

    let expires_at = laravel::now().plus(form.duration.days().days());

    db::transaction(async |_| {
        for (workflow_id, ids) in &groups {
            let definition = WorkflowDefinition::find_or_fail(*workflow_id).await?;
            if !definition.is_active {
                laravel::abort!(422, format!("流程「{}」已停用，无法发起申请。", definition.name));
            }
            let title = format!("{} 申请 {} 个角色", actor.name, ids.len());
            let role_ids_json = serde_json::Value::Array(ids.iter().map(|id| serde_json::json!(*id)).collect());

            let application = create!(RoleApplication {
                applicant_id: actor.id,
                role_ids: role_ids_json,
                duration: form.duration,
                expires_at: expires_at.clone(),
                reason: &form.reason,
                status: InstanceStatus::Pending,
                workflow_instance_id: None,
            })
            .await?;

            let instance = approval::submit(&definition, "role_application", application.id, &title, actor.id).await?;

            update!(RoleApplication::query().filter(RoleApplication::id.eq(application.id)) {
                workflow_instance_id: Some(instance.id),
            })
            .await?;
        }

        Ok(())
    })
    .await?;

    inertia::flash("toast", "申请已提交。")?;

    Ok(Redirect::to("/approvals"))
}

pub async fn show(Authenticated(actor): Authenticated<User>, application: RoleApplication) -> laravel::Result<Page> {
    let instance = match application.workflow_instance_id {
        Some(id) => WorkflowInstance::find(id).await?,
        None => None,
    };

    let is_approver = match &instance {
        Some(instance) => WorkflowTask::query()
            .filter(WorkflowTask::workflow_instance_id.eq(instance.id) & WorkflowTask::assignee_id.eq(actor.id))
            .exists()
            .await?,
        None => false,
    };

    if application.applicant_id != actor.id && !is_approver {
        laravel::abort!(403, "无权查看该申请。");
    }

    let records: Vec<WorkflowRecord> = match &instance {
        Some(instance) => {
            WorkflowRecord::query()
                .filter(WorkflowRecord::workflow_instance_id.eq(instance.id))
                .order_by(WorkflowRecord::id)
                .get()
                .await?
        }
        None => Vec::new(),
    };

    let workflow_nodes: Vec<WorkflowNode> = match &instance {
        Some(instance) => {
            WorkflowNode::query()
                .filter(WorkflowNode::workflow_definition_id.eq(instance.workflow_definition_id))
                .order_by(WorkflowNode::sort_order)
                .order_by(WorkflowNode::id)
                .get()
                .await?
        }
        None => Vec::new(),
    };

    let operator_ids: Vec<i64> = records.iter().map(|record| record.operator_id).collect();
    let operators: Vec<User> = User::query().filter(User::id.is_in(&operator_ids)).get().await?;
    let names: HashMap<i64, String> = operators
        .into_iter()
        .map(|user| (user.id, user_display(&user)))
        .collect();

    let mut node_records: HashMap<i64, Vec<RecordView>> = HashMap::new();
    let mut submit_record: Option<RecordView> = None;

    for record in &records {
        let view = RecordView {
            id: record.id,
            operator_name: names
                .get(&record.operator_id)
                .cloned()
                .unwrap_or_else(|| "未知用户".to_owned()),
            action: record.action.clone(),
            comment: record.comment.clone(),
            created_at: record.created_at,
        };

        match record.workflow_node_id {
            Some(node_id) => node_records.entry(node_id).or_default().push(view),
            None => submit_record = Some(view),
        }
    }

    let approved_nodes: HashSet<i64> = records
        .iter()
        .filter(|record| record.action == "approve")
        .filter_map(|record| record.workflow_node_id)
        .collect();
    let rejected_nodes: HashSet<i64> = records
        .iter()
        .filter(|record| record.action == "reject")
        .filter_map(|record| record.workflow_node_id)
        .collect();

    let current_node = match &instance {
        Some(instance) => pending_node(instance).await?,
        None => None,
    };

    let instance_pending = instance.as_ref().is_some_and(|i| i.status == InstanceStatus::Pending);
    let current_node_id = instance.as_ref().and_then(|i| i.current_node_id);

    let mut nodes: Vec<NodeProgressView> = Vec::new();
    for node in workflow_nodes {
        let status = if rejected_nodes.contains(&node.id) {
            NodeStatus::Rejected
        } else if instance_pending && current_node_id == Some(node.id) {
            NodeStatus::Current
        } else if approved_nodes.contains(&node.id) {
            NodeStatus::Done
        } else {
            NodeStatus::Pending
        };
        let records = node_records.remove(&node.id).unwrap_or_default();

        let assignees = match status {
            NodeStatus::Current => current_node
                .as_ref()
                .map(|current| current.assignees.clone())
                .unwrap_or_default(),
            NodeStatus::Pending => {
                let Some(initiator_id) = instance.as_ref().map(|i| i.initiator_id) else {
                    continue;
                };
                let ids = approval::resolve_approvers(&node, initiator_id).await?;
                User::query()
                    .filter(User::id.is_in(&ids))
                    .get()
                    .await?
                    .into_iter()
                    .map(|user| user_display(&user))
                    .collect()
            }
            _ => Vec::new(),
        };

        nodes.push(NodeProgressView {
            id: node.id,
            name: node.name,
            status,
            records,
            assignees,
        });
    }

    let my_task = match &instance {
        Some(instance) => {
            WorkflowTask::query()
                .filter(
                    WorkflowTask::workflow_instance_id.eq(instance.id)
                        & WorkflowTask::assignee_id.eq(actor.id)
                        & WorkflowTask::status.eq(TaskStatus::Pending),
                )
                .first()
                .await?
        }
        None => None,
    };

    let role_ids: Vec<i64> = serde_json::from_value(application.role_ids.clone()).unwrap_or_default();
    let roles: Vec<Role> = Role::query().filter(Role::id.is_in(&role_ids)).get().await?;

    let users = available_users().await?;

    Ok(inertia::render(
        "Approvals/Show",
        props! { application, instance, nodes, submit_record, roles, my_task, current_node, users },
    ))
}

pub async fn withdraw(
    Authenticated(actor): Authenticated<User>,
    application: RoleApplication,
) -> laravel::Result<Redirect> {
    if application.applicant_id != actor.id {
        laravel::abort!(403, "只能撤回自己的申请。");
    }

    let Some(instance_id) = application.workflow_instance_id else {
        laravel::abort!(422, "该申请尚未进入审批流程。");
    };
    let instance = WorkflowInstance::find_or_fail(instance_id).await?;

    if instance.status != InstanceStatus::Pending {
        laravel::abort!(422, "该申请已结束，无法撤回。");
    }

    db::transaction(async |_| {
        approval::withdraw(&instance, actor.id).await?;

        update!(RoleApplication::query().filter(RoleApplication::id.eq(application.id)) {
            status: InstanceStatus::Withdrawn,
        })
        .await?;

        Ok(())
    })
    .await?;

    inertia::flash("toast", "申请已撤回。")?;

    Ok(Redirect::back())
}

async fn applicable_roles(actor: &User) -> laravel::Result<Vec<Role>> {
    let held = held_role_ids(actor).await?;

    Role::query()
        .filter(Role::not_deleted() & Role::is_system.eq(false))
        .filter(Role::id.is_not_in(&held))
        .with(Role::permissions.query(|permissions| permissions.filter(Permission::not_deleted())))
        .order_by(Role::id)
        .get()
        .await
}

async fn held_role_ids(actor: &User) -> laravel::Result<Vec<i64>> {
    let roles = actor
        .roles()
        .joined()
        .query(|roles| roles.filter(Membership::expires_at.is_null() | Membership::expires_at.gt(laravel::now())))
        .get()
        .await?;

    Ok(roles.into_iter().map(|role| role.id).collect())
}

async fn pending_node(instance: &WorkflowInstance) -> laravel::Result<Option<PendingNodeView>> {
    if instance.status != InstanceStatus::Pending {
        return Ok(None);
    }

    let Some(node_id) = instance.current_node_id else {
        return Ok(None);
    };

    let Some(node) = WorkflowNode::find(node_id).await? else {
        return Ok(None);
    };

    let tasks = WorkflowTask::query()
        .filter(WorkflowTask::workflow_node_id.eq(node_id) & WorkflowTask::status.eq(TaskStatus::Pending))
        .get()
        .await?;

    let assignee_ids: Vec<i64> = tasks.iter().map(|task| task.assignee_id).collect();
    let assignees = User::query()
        .filter(User::id.is_in(&assignee_ids))
        .get()
        .await?
        .into_iter()
        .map(|user| user_display(&user))
        .collect();

    Ok(Some(PendingNodeView {
        name: node.name,
        assignees,
    }))
}

fn user_display(user: &User) -> String {
    match &user.username {
        Some(username) => format!("{}({})", username, user.name),
        None => user.name.clone(),
    }
}
