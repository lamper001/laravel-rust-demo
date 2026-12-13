use laravel::model::{create, update};

use crate::models::{
    InstanceStatus, NodeApproverType, Permission, Role, SignType, TaskStatus, User, WorkflowDefinition,
    WorkflowInstance, WorkflowNode, WorkflowRecord, WorkflowTask,
};

pub enum ApproveOutcome {
    NodeAdvanced,
    Completed,
    AwaitingOthers,
    AlreadyHandled,
}

pub async fn submit(
    definition: &WorkflowDefinition,
    subject_type: &str,
    subject_id: i64,
    title: &str,
    initiator_id: i64,
) -> laravel::Result<WorkflowInstance> {
    let nodes = nodes_of(definition.id).await?;
    let Some(first) = nodes.first() else {
        laravel::abort!(500, "该流程定义没有审批节点。");
    };

    for node in &nodes {
        if resolve_approvers(node, initiator_id).await?.is_empty() {
            laravel::abort!(422, format!("审批节点「{}」没有可用的审批人。", node.name));
        }
    }

    let instance = create!(WorkflowInstance {
        workflow_definition_id: definition.id,
        subject_type,
        subject_id,
        title,
        status: InstanceStatus::Pending,
        current_node_id: Some(first.id),
        initiator_id,
    })
    .await?;

    create!(WorkflowRecord {
        workflow_instance_id: instance.id,
        operator_id: initiator_id,
        action: "submit",
    })
    .await?;

    create_tasks(&instance, first).await?;

    Ok(instance)
}

pub async fn approve(
    task: &WorkflowTask,
    operator_id: i64,
    comment: Option<String>,
) -> laravel::Result<ApproveOutcome> {
    let acted = update!(WorkflowTask::query()
        .filter(WorkflowTask::id.eq(task.id) & WorkflowTask::status.eq(TaskStatus::Pending))
    {
        status: TaskStatus::Approved,
        action: "approve",
        comment: &comment,
        acted_at: laravel::now(),
    })
    .await?;

    if acted == 0 {
        return Ok(ApproveOutcome::AlreadyHandled);
    }

    create!(WorkflowRecord {
        workflow_instance_id: task.workflow_instance_id,
        workflow_node_id: Some(task.workflow_node_id),
        operator_id,
        action: "approve",
        comment,
    })
    .await?;

    let instance = match WorkflowInstance::find(task.workflow_instance_id).await? {
        Some(instance) => instance,
        None => laravel::abort!(500, "审批任务关联的流程实例不存在。"),
    };

    let node = match WorkflowNode::find(task.workflow_node_id).await? {
        Some(node) => node,
        None => laravel::abort!(500, "审批任务关联的节点不存在。"),
    };

    match node.sign_type {
        SignType::Any => {
            let has_added = WorkflowTask::query()
                .filter(WorkflowTask::workflow_node_id.eq(node.id) & WorkflowTask::is_added.eq(true))
                .exists()
                .await?;

            if has_added {
                let remaining = WorkflowTask::query()
                    .filter(WorkflowTask::workflow_node_id.eq(node.id) & WorkflowTask::status.eq(TaskStatus::Pending))
                    .count()
                    .await?;

                if remaining > 0 {
                    Ok(ApproveOutcome::AwaitingOthers)
                } else {
                    advance_instance(&instance).await
                }
            } else {
                cancel_pending_tasks(instance.id, Some(node.id)).await?;
                advance_auto_approving(&instance, operator_id).await
            }
        }
        SignType::All => {
            let remaining = WorkflowTask::query()
                .filter(WorkflowTask::workflow_node_id.eq(node.id) & WorkflowTask::status.eq(TaskStatus::Pending))
                .count()
                .await?;

            if remaining > 0 {
                Ok(ApproveOutcome::AwaitingOthers)
            } else {
                advance_instance(&instance).await
            }
        }
        SignType::Sequential => {
            if activate_next_sequential(&instance, &node).await? {
                Ok(ApproveOutcome::AwaitingOthers)
            } else {
                advance_instance(&instance).await
            }
        }
    }
}

pub async fn reject(task: &WorkflowTask, operator_id: i64, comment: Option<String>) -> laravel::Result<bool> {
    let acted = update!(WorkflowTask::query()
        .filter(WorkflowTask::id.eq(task.id) & WorkflowTask::status.eq(TaskStatus::Pending))
    {
        status: TaskStatus::Rejected,
        action: "reject",
        comment: &comment,
        acted_at: laravel::now(),
    })
    .await?;

    if acted == 0 {
        return Ok(false);
    }

    create!(WorkflowRecord {
        workflow_instance_id: task.workflow_instance_id,
        workflow_node_id: Some(task.workflow_node_id),
        operator_id,
        action: "reject",
        comment,
    })
    .await?;

    update!(WorkflowInstance::query().filter(WorkflowInstance::id.eq(task.workflow_instance_id)) {
        status: InstanceStatus::Rejected,
        current_node_id: None::<i64>,
    })
    .await?;

    cancel_pending_tasks(task.workflow_instance_id, None).await?;

    Ok(true)
}

pub async fn withdraw(instance: &WorkflowInstance, operator_id: i64) -> laravel::Result<bool> {
    let acted = update!(WorkflowInstance::query()
        .filter(WorkflowInstance::id.eq(instance.id) & WorkflowInstance::status.eq(InstanceStatus::Pending))
    {
        status: InstanceStatus::Withdrawn,
        current_node_id: None::<i64>,
    })
    .await?;

    if acted == 0 {
        return Ok(false);
    }

    create!(WorkflowRecord {
        workflow_instance_id: instance.id,
        operator_id,
        action: "withdraw",
    })
    .await?;

    cancel_pending_tasks(instance.id, None).await?;

    Ok(true)
}

pub async fn transfer(task: &WorkflowTask, operator_id: i64, to_user_ids: &[i64]) -> laravel::Result<bool> {
    let acted = update!(WorkflowTask::query()
        .filter(WorkflowTask::id.eq(task.id) & WorkflowTask::status.eq(TaskStatus::Pending))
    {
        status: TaskStatus::Transferred,
        acted_at: laravel::now(),
    })
    .await?;

    if acted == 0 {
        return Ok(false);
    }

    let names = User::query()
        .filter(User::id.is_in(to_user_ids))
        .get()
        .await?
        .into_iter()
        .map(|user| user.name)
        .collect::<Vec<_>>()
        .join("、");

    create!(WorkflowRecord {
        workflow_instance_id: task.workflow_instance_id,
        workflow_node_id: Some(task.workflow_node_id),
        operator_id,
        action: "transfer",
        comment: Some(format!("转交给 {names}")),
    })
    .await?;

    for user_id in to_user_ids {
        create!(WorkflowTask {
            workflow_instance_id: task.workflow_instance_id,
            workflow_node_id: task.workflow_node_id,
            assignee_id: *user_id,
            status: TaskStatus::Pending,
        })
        .await?;
    }

    Ok(true)
}

pub async fn add_signers(task: &WorkflowTask, operator_id: i64, user_ids: &[i64]) -> laravel::Result<()> {
    for user_id in user_ids {
        create!(WorkflowTask {
            workflow_instance_id: task.workflow_instance_id,
            workflow_node_id: task.workflow_node_id,
            assignee_id: *user_id,
            status: TaskStatus::Pending,
            is_added: true,
        })
        .await?;
    }

    let names = User::query()
        .filter(User::id.is_in(user_ids))
        .get()
        .await?
        .into_iter()
        .map(|user| user.name)
        .collect::<Vec<_>>()
        .join("、");

    create!(WorkflowRecord {
        workflow_instance_id: task.workflow_instance_id,
        workflow_node_id: Some(task.workflow_node_id),
        operator_id,
        action: "add",
        comment: Some(format!("加签 {names}")),
    })
    .await?;

    Ok(())
}

async fn advance_instance(instance: &WorkflowInstance) -> laravel::Result<ApproveOutcome> {
    let nodes = nodes_of(instance.workflow_definition_id).await?;

    let Some(current_id) = instance.current_node_id else {
        laravel::abort!(500, "流程实例没有当前节点。");
    };

    let Some(start) = nodes.iter().position(|node| node.id == current_id) else {
        laravel::abort!(500, "流程实例的当前节点不存在。");
    };

    let mut index = start + 1;
    while let Some(node) = nodes.get(index) {
        if create_tasks(instance, node).await? {
            update!(WorkflowInstance::query().filter(WorkflowInstance::id.eq(instance.id)) {
                current_node_id: Some(node.id),
            })
            .await?;

            return Ok(ApproveOutcome::NodeAdvanced);
        }

        index += 1;
    }

    update!(WorkflowInstance::query().filter(WorkflowInstance::id.eq(instance.id)) {
        status: InstanceStatus::Approved,
        current_node_id: None::<i64>,
    })
    .await?;

    Ok(ApproveOutcome::Completed)
}

async fn advance_auto_approving(instance: &WorkflowInstance, operator_id: i64) -> laravel::Result<ApproveOutcome> {
    let nodes = nodes_of(instance.workflow_definition_id).await?;

    let Some(current_id) = instance.current_node_id else {
        laravel::abort!(500, "流程实例没有当前节点。");
    };

    let Some(start) = nodes.iter().position(|node| node.id == current_id) else {
        laravel::abort!(500, "流程实例的当前节点不存在。");
    };

    let mut index = start + 1;
    while let Some(node) = nodes.get(index) {
        let approvers = resolve_approvers(node, instance.initiator_id).await?;

        if approvers.is_empty() {
            index += 1;
            continue;
        }

        if node.sign_type == SignType::Any && approvers.contains(&operator_id) {
            create!(WorkflowRecord {
                workflow_instance_id: instance.id,
                workflow_node_id: Some(node.id),
                operator_id,
                action: "approve",
            })
            .await?;

            create!(WorkflowTask {
                workflow_instance_id: instance.id,
                workflow_node_id: node.id,
                assignee_id: operator_id,
                status: TaskStatus::Approved,
                action: "approve",
                acted_at: laravel::now(),
            })
            .await?;

            index += 1;
        } else {
            create_tasks_from_assignees(instance, node, &approvers).await?;
            update!(WorkflowInstance::query().filter(WorkflowInstance::id.eq(instance.id)) {
                current_node_id: Some(node.id),
            })
            .await?;

            return Ok(ApproveOutcome::NodeAdvanced);
        }
    }

    update!(WorkflowInstance::query().filter(WorkflowInstance::id.eq(instance.id)) {
        status: InstanceStatus::Approved,
        current_node_id: None::<i64>,
    })
    .await?;

    Ok(ApproveOutcome::Completed)
}

async fn create_tasks(instance: &WorkflowInstance, node: &WorkflowNode) -> laravel::Result<bool> {
    let assignees = resolve_approvers(node, instance.initiator_id).await?;

    if assignees.is_empty() {
        return Ok(false);
    }

    create_tasks_from_assignees(instance, node, &assignees).await?;

    Ok(true)
}

async fn create_tasks_from_assignees(
    instance: &WorkflowInstance,
    node: &WorkflowNode,
    assignees: &[i64],
) -> laravel::Result<()> {
    match node.sign_type {
        SignType::Sequential => create_task(instance, node, assignees[0]).await?,
        _ => {
            for assignee in assignees {
                create_task(instance, node, *assignee).await?;
            }
        }
    }

    Ok(())
}

async fn create_task(instance: &WorkflowInstance, node: &WorkflowNode, assignee_id: i64) -> laravel::Result<()> {
    create!(WorkflowTask {
        workflow_instance_id: instance.id,
        workflow_node_id: node.id,
        assignee_id: assignee_id,
        status: TaskStatus::Pending,
    })
    .await?;

    Ok(())
}

async fn activate_next_sequential(instance: &WorkflowInstance, node: &WorkflowNode) -> laravel::Result<bool> {
    let assignees = resolve_approvers(node, instance.initiator_id).await?;

    let assigned: Vec<i64> = WorkflowTask::query()
        .filter(WorkflowTask::workflow_node_id.eq(node.id))
        .pluck(WorkflowTask::assignee_id)
        .await?;

    let Some(next) = assignees.into_iter().find(|id| !assigned.contains(id)) else {
        return Ok(false);
    };

    create_task(instance, node, next).await?;

    Ok(true)
}

async fn cancel_pending_tasks(instance_id: i64, node_id: Option<i64>) -> laravel::Result<()> {
    let mut query = WorkflowTask::query()
        .filter(WorkflowTask::workflow_instance_id.eq(instance_id) & WorkflowTask::status.eq(TaskStatus::Pending));

    if let Some(node_id) = node_id {
        query = query.filter(WorkflowTask::workflow_node_id.eq(node_id));
    }

    update!(query {
        status: TaskStatus::Cancelled
    })
    .await?;

    Ok(())
}

async fn nodes_of(definition_id: i64) -> laravel::Result<Vec<WorkflowNode>> {
    WorkflowNode::query()
        .filter(WorkflowNode::workflow_definition_id.eq(definition_id))
        .order_by(WorkflowNode::sort_order)
        .order_by(WorkflowNode::id)
        .get()
        .await
}

pub async fn resolve_approvers(node: &WorkflowNode, initiator_id: i64) -> laravel::Result<Vec<i64>> {
    let mut ids = match node.approver_type {
        NodeApproverType::SuperAdmin => super_admin_ids().await?,
        NodeApproverType::Permission => {
            let Some(value) = node.approver_value.as_deref() else {
                laravel::abort!(500, "审批节点缺少权限码。");
            };
            user_ids_with_permission(value).await?
        }
        NodeApproverType::Role => {
            let Some(value) = node.approver_value.as_deref() else {
                laravel::abort!(500, "审批节点缺少角色标识。");
            };
            user_ids_in_role(value).await?
        }
        NodeApproverType::User => {
            let Some(value) = node.approver_value.as_deref() else {
                laravel::abort!(500, "审批节点缺少审批人。");
            };
            let usernames: Vec<String> = serde_json::from_str(value).unwrap_or_else(|_| vec![value.to_owned()]);
            let mut ids = Vec::new();
            for username in usernames {
                if let Some(user) = User::first_where(
                    (User::username.eq(username.as_str()) | User::name.eq(username.as_str()))
                        & User::is_active.eq(true)
                        & User::not_deleted(),
                )
                .await?
                {
                    ids.push(user.id);
                }
            }
            ids
        }
    };

    ids.retain(|id| *id != initiator_id);
    ids.sort_unstable();
    ids.dedup();

    if matches!(
        node.approver_type,
        NodeApproverType::Permission | NodeApproverType::Role
    ) {
        ids.truncate(10);
    }

    Ok(ids)
}

async fn super_admin_ids() -> laravel::Result<Vec<i64>> {
    User::query()
        .filter(User::is_super_admin.eq(true) & User::is_active.eq(true) & User::not_deleted())
        .pluck(User::id)
        .await
}

async fn user_ids_with_permission(code: &str) -> laravel::Result<Vec<i64>> {
    let mut ids = super_admin_ids().await?;

    let Some(permission) = Permission::first_where(Permission::code.eq(code) & Permission::not_deleted()).await? else {
        return Ok(ids);
    };

    let roles: Vec<Role> = permission.roles().query().filter(Role::not_deleted()).get().await?;

    for role in roles {
        let users: Vec<User> = role
            .users()
            .query()
            .filter(User::is_active.eq(true) & User::not_deleted())
            .get()
            .await?;
        ids.extend(users.into_iter().map(|user| user.id));
    }

    ids.sort_unstable();
    ids.dedup();

    Ok(ids)
}

async fn user_ids_in_role(code: &str) -> laravel::Result<Vec<i64>> {
    let Some(role) = Role::first_where(Role::code.eq(code) & Role::not_deleted()).await? else {
        return Ok(Vec::new());
    };

    let users = role
        .users()
        .query()
        .filter(User::is_active.eq(true) & User::not_deleted())
        .get()
        .await?;

    Ok(users.into_iter().map(|user| user.id).collect())
}
