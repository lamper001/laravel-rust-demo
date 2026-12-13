mod support;

use app::actions::approval::{self, ApproveOutcome};
use app::models::{
    InstanceStatus, NodeApproverType, Role, SignType, TaskStatus, User, WorkflowDefinition, WorkflowInstance,
    WorkflowNode, WorkflowRecord, WorkflowTask,
};
use laravel::model::create;
use laravel::testing::prelude::*;

async fn flow_with_node(
    code: &str,
    approver_type: NodeApproverType,
    approver_value: Option<&str>,
) -> laravel::Result<WorkflowDefinition> {
    let definition = create!(WorkflowDefinition {
        name: "测试流程", code
    })
    .await?;

    create!(WorkflowNode {
        workflow_definition_id: definition.id,
        name: "一级审批",
        approver_type,
        approver_value: approver_value.map(str::to_string),
    })
    .await?;

    Ok(definition)
}

async fn pending_task(instance_id: i64) -> laravel::Result<WorkflowTask> {
    let task = WorkflowTask::query()
        .filter(WorkflowTask::workflow_instance_id.eq(instance_id) & WorkflowTask::status.eq(TaskStatus::Pending))
        .first()
        .await?;

    match task {
        Some(task) => Ok(task),
        None => laravel::abort!(500, "没有待处理任务。"),
    }
}

#[laravel::test]
async fn submit_creates_instance_and_pending_task(_app: Application) -> laravel::Result<()> {
    let initiator = User::factory().create().await?;
    let approver = support::admin().await?;
    let definition = flow_with_node("submit_test", NodeApproverType::SuperAdmin, None).await?;

    let instance = approval::submit(&definition, "role_application", 1, "测试申请", initiator.id).await?;

    assert_eq!(instance.status, InstanceStatus::Pending);

    let tasks = WorkflowTask::query()
        .filter(WorkflowTask::workflow_instance_id.eq(instance.id))
        .get()
        .await?;
    assert_eq!(tasks.len(), 1);
    assert_eq!(tasks[0].assignee_id, approver.id);
    assert_eq!(tasks[0].status, TaskStatus::Pending);

    Ok(())
}

#[laravel::test]
async fn approve_completes_single_node_and_cancels_siblings(_app: Application) -> laravel::Result<()> {
    let initiator = User::factory().create().await?;
    let approver = support::admin().await?;
    let other = support::admin().await?;
    let definition = flow_with_node("or_sign_test", NodeApproverType::SuperAdmin, None).await?;

    let instance = approval::submit(&definition, "role_application", 1, "测试申请", initiator.id).await?;

    let tasks = WorkflowTask::query()
        .filter(WorkflowTask::workflow_instance_id.eq(instance.id))
        .order_by(WorkflowTask::id)
        .get()
        .await?;
    assert_eq!(tasks.len(), 2);

    let outcome = approval::approve(&tasks[0], approver.id, None).await?;
    assert!(matches!(outcome, ApproveOutcome::Completed));

    let instance = WorkflowInstance::find_or_fail(instance.id).await?;
    assert_eq!(instance.status, InstanceStatus::Approved);

    let tasks = WorkflowTask::query()
        .filter(WorkflowTask::workflow_instance_id.eq(instance.id))
        .order_by(WorkflowTask::id)
        .get()
        .await?;
    assert_eq!(tasks[0].status, TaskStatus::Approved);
    assert_eq!(tasks[1].status, TaskStatus::Cancelled);
    assert_eq!(tasks[1].assignee_id, other.id);

    Ok(())
}

#[laravel::test]
async fn approve_advances_through_multiple_nodes(_app: Application) -> laravel::Result<()> {
    let initiator = User::factory().create().await?;
    let approver = support::admin().await?;
    let other = create!(User::factory() {
        username: "second_approver",
    })
    .await?;

    let definition = create!(WorkflowDefinition {
        name: "测试流程",
        code: "multi_node_test",
    })
    .await?;

    create!(WorkflowNode {
        workflow_definition_id: definition.id,
        name: "一级审批",
        sort_order: 1,
        approver_type: NodeApproverType::SuperAdmin,
        approver_value: None::<String>,
    })
    .await?;
    create!(WorkflowNode {
        workflow_definition_id: definition.id,
        name: "二级审批",
        sort_order: 2,
        approver_type: NodeApproverType::User,
        approver_value: Some("second_approver".to_owned()),
    })
    .await?;

    let instance = approval::submit(&definition, "role_application", 1, "测试申请", initiator.id).await?;

    let first = pending_task(instance.id).await?;
    let outcome = approval::approve(&first, approver.id, None).await?;
    assert!(matches!(outcome, ApproveOutcome::NodeAdvanced));

    let instance = WorkflowInstance::find_or_fail(instance.id).await?;
    assert_eq!(instance.status, InstanceStatus::Pending);

    let second = pending_task(instance.id).await?;
    assert_ne!(second.workflow_node_id, first.workflow_node_id);
    assert_eq!(instance.current_node_id, Some(second.workflow_node_id));
    assert_eq!(second.assignee_id, other.id);

    let outcome = approval::approve(&second, other.id, None).await?;
    assert!(matches!(outcome, ApproveOutcome::Completed));

    let instance = WorkflowInstance::find_or_fail(instance.id).await?;
    assert_eq!(instance.status, InstanceStatus::Approved);

    Ok(())
}

#[laravel::test]
async fn approve_is_idempotent(_app: Application) -> laravel::Result<()> {
    let initiator = User::factory().create().await?;
    let approver = support::admin().await?;
    let definition = flow_with_node("idempotent_test", NodeApproverType::SuperAdmin, None).await?;

    let instance = approval::submit(&definition, "role_application", 1, "测试申请", initiator.id).await?;
    let task = pending_task(instance.id).await?;

    let first = approval::approve(&task, approver.id, None).await?;
    assert!(matches!(first, ApproveOutcome::Completed));

    let second = approval::approve(&task, approver.id, None).await?;
    assert!(matches!(second, ApproveOutcome::AlreadyHandled));

    Ok(())
}

#[laravel::test]
async fn reject_rejects_instance(_app: Application) -> laravel::Result<()> {
    let initiator = User::factory().create().await?;
    let approver = support::admin().await?;
    let definition = flow_with_node("reject_test", NodeApproverType::SuperAdmin, None).await?;

    let instance = approval::submit(&definition, "role_application", 1, "测试申请", initiator.id).await?;
    let task = pending_task(instance.id).await?;

    let acted = approval::reject(&task, approver.id, Some("不同意".to_string())).await?;
    assert!(acted);

    let instance = WorkflowInstance::find_or_fail(instance.id).await?;
    assert_eq!(instance.status, InstanceStatus::Rejected);

    Ok(())
}

#[laravel::test]
async fn withdraw_withdraws_instance_and_cancels_tasks(_app: Application) -> laravel::Result<()> {
    let initiator = User::factory().create().await?;
    let _approver = support::admin().await?;
    let definition = flow_with_node("withdraw_test", NodeApproverType::SuperAdmin, None).await?;

    let instance = approval::submit(&definition, "role_application", 1, "测试申请", initiator.id).await?;

    let acted = approval::withdraw(&instance, initiator.id).await?;
    assert!(acted);

    let instance = WorkflowInstance::find_or_fail(instance.id).await?;
    assert_eq!(instance.status, InstanceStatus::Withdrawn);

    let pending = WorkflowTask::query()
        .filter(WorkflowTask::workflow_instance_id.eq(instance.id) & WorkflowTask::status.eq(TaskStatus::Pending))
        .count()
        .await?;
    assert_eq!(pending, 0);

    Ok(())
}

#[laravel::test]
async fn role_rule_resolves_role_members(_app: Application) -> laravel::Result<()> {
    let initiator = User::factory().create().await?;
    let approver = User::factory().create().await?;
    let role = create!(Role {
        name: "审批角色",
        code: "approval_test_role",
    })
    .await?;
    approver.roles().attach(&role).await?;

    let definition = flow_with_node("role_test", NodeApproverType::Role, Some("approval_test_role")).await?;

    let instance = approval::submit(&definition, "role_application", 1, "测试申请", initiator.id).await?;

    let task = pending_task(instance.id).await?;
    assert_eq!(task.assignee_id, approver.id);

    Ok(())
}

#[laravel::test]
async fn initiator_is_excluded_from_approvers(_app: Application) -> laravel::Result<()> {
    let initiator = support::admin().await?;
    let other = support::admin().await?;
    let definition = flow_with_node("exclude_test", NodeApproverType::SuperAdmin, None).await?;

    let instance = approval::submit(&definition, "role_application", 1, "测试申请", initiator.id).await?;

    let tasks = WorkflowTask::query()
        .filter(WorkflowTask::workflow_instance_id.eq(instance.id))
        .get()
        .await?;
    assert_eq!(tasks.len(), 1);
    assert_eq!(tasks[0].assignee_id, other.id);

    Ok(())
}

#[laravel::test]
async fn all_sign_requires_all_approvers(_app: Application) -> laravel::Result<()> {
    let initiator = User::factory().create().await?;
    let _first = support::admin().await?;
    let _second = support::admin().await?;

    let definition = create!(WorkflowDefinition {
        name: "测试流程",
        code: "all_sign",
    })
    .await?;
    create!(WorkflowNode {
        workflow_definition_id: definition.id,
        name: "会签节点",
        approver_type: NodeApproverType::SuperAdmin,
        approver_value: None::<String>,
        sign_type: SignType::All,
    })
    .await?;

    let instance = approval::submit(&definition, "role_application", 1, "测试申请", initiator.id).await?;

    let tasks = WorkflowTask::query()
        .filter(WorkflowTask::workflow_instance_id.eq(instance.id))
        .order_by(WorkflowTask::id)
        .get()
        .await?;
    assert_eq!(tasks.len(), 2);

    let outcome = approval::approve(&tasks[0], tasks[0].assignee_id, None).await?;
    assert!(matches!(outcome, ApproveOutcome::AwaitingOthers));

    let instance = WorkflowInstance::find_or_fail(instance.id).await?;
    assert_eq!(instance.status, InstanceStatus::Pending);

    let outcome = approval::approve(&tasks[1], tasks[1].assignee_id, None).await?;
    assert!(matches!(outcome, ApproveOutcome::Completed));

    let instance = WorkflowInstance::find_or_fail(instance.id).await?;
    assert_eq!(instance.status, InstanceStatus::Approved);

    Ok(())
}

#[laravel::test]
async fn sequential_sign_activates_one_at_a_time(_app: Application) -> laravel::Result<()> {
    let initiator = User::factory().create().await?;
    let _first = support::admin().await?;
    let _second = support::admin().await?;

    let definition = create!(WorkflowDefinition {
        name: "测试流程",
        code: "sequential_sign",
    })
    .await?;
    create!(WorkflowNode {
        workflow_definition_id: definition.id,
        name: "依次签节点",
        approver_type: NodeApproverType::SuperAdmin,
        approver_value: None::<String>,
        sign_type: SignType::Sequential,
    })
    .await?;

    let instance = approval::submit(&definition, "role_application", 1, "测试申请", initiator.id).await?;

    let tasks = WorkflowTask::query()
        .filter(WorkflowTask::workflow_instance_id.eq(instance.id))
        .get()
        .await?;
    assert_eq!(tasks.len(), 1);

    let outcome = approval::approve(&tasks[0], tasks[0].assignee_id, None).await?;
    assert!(matches!(outcome, ApproveOutcome::AwaitingOthers));

    let second = pending_task(instance.id).await?;
    assert_ne!(second.assignee_id, tasks[0].assignee_id);

    let outcome = approval::approve(&second, second.assignee_id, None).await?;
    assert!(matches!(outcome, ApproveOutcome::Completed));

    let instance = WorkflowInstance::find_or_fail(instance.id).await?;
    assert_eq!(instance.status, InstanceStatus::Approved);

    Ok(())
}

#[laravel::test]
async fn user_rule_resolves_by_username(_app: Application) -> laravel::Result<()> {
    let initiator = User::factory().create().await?;
    let approver = create!(User::factory() {
        username: "approver1",
    })
    .await?;

    let definition = flow_with_node("user_rule", NodeApproverType::User, Some("approver1")).await?;

    let instance = approval::submit(&definition, "role_application", 1, "测试申请", initiator.id).await?;

    let task = pending_task(instance.id).await?;
    assert_eq!(task.assignee_id, approver.id);

    Ok(())
}

#[laravel::test]
async fn consecutive_any_nodes_auto_approve(_app: Application) -> laravel::Result<()> {
    let initiator = User::factory().create().await?;
    let approver = support::admin().await?;

    let definition = create!(WorkflowDefinition {
        name: "测试流程",
        code: "auto_approve",
    })
    .await?;
    create!(WorkflowNode {
        workflow_definition_id: definition.id,
        name: "一级",
        sort_order: 1,
        approver_type: NodeApproverType::SuperAdmin,
        approver_value: None::<String>,
        sign_type: SignType::Any,
    })
    .await?;
    create!(WorkflowNode {
        workflow_definition_id: definition.id,
        name: "二级",
        sort_order: 2,
        approver_type: NodeApproverType::SuperAdmin,
        approver_value: None::<String>,
        sign_type: SignType::Any,
    })
    .await?;

    let instance = approval::submit(&definition, "role_application", 1, "测试申请", initiator.id).await?;

    let task = pending_task(instance.id).await?;
    let outcome = approval::approve(&task, approver.id, None).await?;
    assert!(matches!(outcome, ApproveOutcome::Completed));

    let instance = WorkflowInstance::find_or_fail(instance.id).await?;
    assert_eq!(instance.status, InstanceStatus::Approved);

    let records = WorkflowRecord::query()
        .filter(WorkflowRecord::workflow_instance_id.eq(instance.id) & WorkflowRecord::action.eq("approve"))
        .count()
        .await?;
    assert_eq!(records, 2);

    Ok(())
}

#[laravel::test]
async fn auto_approve_stops_at_non_overlapping_node(_app: Application) -> laravel::Result<()> {
    let initiator = User::factory().create().await?;
    let approver = support::admin().await?;
    let other = create!(User::factory() {
        username: "other_approver",
    })
    .await?;

    let definition = create!(WorkflowDefinition {
        name: "测试流程",
        code: "auto_stop",
    })
    .await?;
    create!(WorkflowNode {
        workflow_definition_id: definition.id,
        name: "一级",
        sort_order: 1,
        approver_type: NodeApproverType::SuperAdmin,
        approver_value: None::<String>,
        sign_type: SignType::Any,
    })
    .await?;
    create!(WorkflowNode {
        workflow_definition_id: definition.id,
        name: "二级",
        sort_order: 2,
        approver_type: NodeApproverType::User,
        approver_value: Some("other_approver".to_owned()),
        sign_type: SignType::Any,
    })
    .await?;

    let instance = approval::submit(&definition, "role_application", 1, "测试申请", initiator.id).await?;

    let task = pending_task(instance.id).await?;
    let outcome = approval::approve(&task, approver.id, None).await?;
    assert!(matches!(outcome, ApproveOutcome::NodeAdvanced));

    let instance = WorkflowInstance::find_or_fail(instance.id).await?;
    assert_eq!(instance.status, InstanceStatus::Pending);

    let task = pending_task(instance.id).await?;
    assert_eq!(task.assignee_id, other.id);

    Ok(())
}

#[laravel::test]
async fn transfer_reassigns_task(_app: Application) -> laravel::Result<()> {
    let initiator = User::factory().create().await?;
    let approver = support::admin().await?;
    let target = User::factory().create().await?;

    let definition = flow_with_node("transfer_test", NodeApproverType::SuperAdmin, None).await?;
    let instance = approval::submit(&definition, "role_application", 1, "测试申请", initiator.id).await?;

    let task = pending_task(instance.id).await?;
    assert_eq!(task.assignee_id, approver.id);

    let ok = approval::transfer(&task, approver.id, &[target.id]).await?;
    assert!(ok);

    let original = WorkflowTask::find_or_fail(task.id).await?;
    assert_eq!(original.status, TaskStatus::Transferred);

    let new_task = pending_task(instance.id).await?;
    assert_eq!(new_task.assignee_id, target.id);

    Ok(())
}

#[laravel::test]
async fn add_signers_creates_pending_tasks(_app: Application) -> laravel::Result<()> {
    let initiator = User::factory().create().await?;
    let approver = support::admin().await?;
    let extra = User::factory().create().await?;

    let definition = flow_with_node("add_sign_test", NodeApproverType::SuperAdmin, None).await?;
    let instance = approval::submit(&definition, "role_application", 1, "测试申请", initiator.id).await?;

    let task = pending_task(instance.id).await?;
    approval::add_signers(&task, approver.id, &[extra.id]).await?;

    let tasks = WorkflowTask::query()
        .filter(WorkflowTask::workflow_instance_id.eq(instance.id))
        .order_by(WorkflowTask::id)
        .get()
        .await?;
    assert_eq!(tasks.len(), 2);

    let added = tasks.iter().find(|t| t.assignee_id == extra.id).unwrap();
    assert!(added.is_added);
    assert_eq!(added.status, TaskStatus::Pending);

    Ok(())
}

#[laravel::test]
async fn add_signers_requires_all_to_approve(_app: Application) -> laravel::Result<()> {
    let initiator = User::factory().create().await?;
    let approver = support::admin().await?;
    let extra = User::factory().create().await?;

    let definition = flow_with_node("add_sign_all", NodeApproverType::SuperAdmin, None).await?;
    let instance = approval::submit(&definition, "role_application", 1, "测试申请", initiator.id).await?;

    let task = pending_task(instance.id).await?;
    approval::add_signers(&task, approver.id, &[extra.id]).await?;

    let outcome = approval::approve(&task, approver.id, None).await?;
    assert!(matches!(outcome, ApproveOutcome::AwaitingOthers));

    let extra_task = pending_task(instance.id).await?;
    assert_eq!(extra_task.assignee_id, extra.id);

    let outcome = approval::approve(&extra_task, extra.id, None).await?;
    assert!(matches!(outcome, ApproveOutcome::Completed));

    let instance = WorkflowInstance::find_or_fail(instance.id).await?;
    assert_eq!(instance.status, InstanceStatus::Approved);

    Ok(())
}

#[laravel::test]
async fn submit_rejects_node_without_approvers(_app: Application) -> laravel::Result<()> {
    let initiator = User::factory().create().await?;

    create!(Role {
        name: "空角色",
        code: "empty_role",
    })
    .await?;

    let definition = flow_with_node("empty_approver", NodeApproverType::Role, Some("empty_role")).await?;

    let result = approval::submit(&definition, "role_application", 1, "测试申请", initiator.id).await;
    assert!(result.is_err());

    Ok(())
}

#[laravel::test]
async fn role_rule_limits_approvers_to_ten(_app: Application) -> laravel::Result<()> {
    let initiator = User::factory().create().await?;
    let role = create!(Role {
        name: "大角色",
        code: "big_role",
    })
    .await?;

    for _ in 0..12 {
        let user = User::factory().create().await?;
        user.roles().attach(&role).await?;
    }

    let definition = flow_with_node("big_role_test", NodeApproverType::Role, Some("big_role")).await?;
    let instance = approval::submit(&definition, "role_application", 1, "测试申请", initiator.id).await?;

    let tasks = WorkflowTask::query()
        .filter(WorkflowTask::workflow_instance_id.eq(instance.id))
        .get()
        .await?;
    assert_eq!(tasks.len(), 10);

    Ok(())
}

#[laravel::test]
async fn advance_skips_node_without_approvers(_app: Application) -> laravel::Result<()> {
    let initiator = User::factory().create().await?;
    let approver = support::admin().await?;
    let second_approver = User::factory().create().await?;

    let role = create!(Role {
        name: "二级角色",
        code: "second_role",
    })
    .await?;
    second_approver.roles().attach(&role).await?;

    let definition = create!(WorkflowDefinition {
        name: "测试流程",
        code: "skip_node",
    })
    .await?;
    create!(WorkflowNode {
        workflow_definition_id: definition.id,
        name: "一级审批",
        sort_order: 1,
        approver_type: NodeApproverType::SuperAdmin,
        approver_value: None::<String>,
        sign_type: SignType::Any,
    })
    .await?;
    create!(WorkflowNode {
        workflow_definition_id: definition.id,
        name: "二级审批",
        sort_order: 2,
        approver_type: NodeApproverType::Role,
        approver_value: Some("second_role".to_owned()),
        sign_type: SignType::Any,
    })
    .await?;

    let instance = approval::submit(&definition, "role_application", 1, "测试申请", initiator.id).await?;

    // 中途失效：移除二级角色的成员
    second_approver.roles().detach(&role).await?;

    let task = pending_task(instance.id).await?;
    let outcome = approval::approve(&task, approver.id, None).await?;

    assert!(matches!(outcome, ApproveOutcome::Completed));

    let instance = WorkflowInstance::find_or_fail(instance.id).await?;
    assert_eq!(instance.status, InstanceStatus::Approved);

    Ok(())
}
