mod support;

use app::actions::rbac;
use app::models::{
    InstanceStatus, NodeApproverType, Role, RoleApplication, SignType, TaskStatus, User, WorkflowDefinition,
    WorkflowNode, WorkflowTask,
};
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

async fn applicable_role(code: &str) -> laravel::Result<Role> {
    create!(Role {
        name: "测试角色", code
    })
    .await
}

async fn submit(app: &Application, user: &User, role_id: i64) {
    let role_id = role_id.to_string();

    app.post("/approvals")
        .acting_as(user)
        .form([
            ("role_ids[]", role_id.as_str()),
            ("duration", "month1"),
            ("reason", "需要该角色"),
        ])
        .await
        .assert_redirect();
}

async fn pending_task(assignee_id: i64) -> WorkflowTask {
    WorkflowTask::query()
        .filter(WorkflowTask::assignee_id.eq(assignee_id) & WorkflowTask::status.eq(TaskStatus::Pending))
        .first()
        .await
        .unwrap()
        .unwrap_or_else(|| panic!("没有待办任务"))
}

#[laravel::test]
async fn user_can_submit_application(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let _approver = support::admin().await?;
    let role = applicable_role("submit_role").await?;

    submit(&app, &user, role.id).await;

    app.assert_database_has(
        "role_applications",
        json!({ "applicant_id": user.id, "status": "pending" }),
    )
    .await;
    app.assert_database_has(
        "workflow_instances",
        json!({ "subject_type": "role_application", "status": "pending" }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn approve_grants_role(app: Application) -> laravel::Result<()> {
    let applicant = User::factory().create().await?;
    let approver = support::admin().await?;
    let role = applicable_role("approve_role").await?;

    submit(&app, &applicant, role.id).await;

    let task = pending_task(approver.id).await;

    app.post(format!("/approval-tasks/{}/approve", task.id))
        .acting_as(&approver)
        .form([("comment", "同意")])
        .await
        .assert_redirect();

    app.assert_database_has("role_user", json!({ "user_id": applicant.id, "role_id": role.id }))
        .await;

    let application = RoleApplication::first_where(RoleApplication::applicant_id.eq(applicant.id))
        .await?
        .unwrap();
    assert_eq!(application.status, InstanceStatus::Approved);

    Ok(())
}

#[laravel::test]
async fn reject_rejects_application_without_grant(app: Application) -> laravel::Result<()> {
    let applicant = User::factory().create().await?;
    let approver = support::admin().await?;
    let role = applicable_role("reject_role").await?;

    submit(&app, &applicant, role.id).await;

    let task = pending_task(approver.id).await;

    app.post(format!("/approval-tasks/{}/reject", task.id))
        .acting_as(&approver)
        .form([("comment", "不同意")])
        .await
        .assert_redirect();

    app.assert_database_missing("role_user", json!({ "user_id": applicant.id, "role_id": role.id }))
        .await;

    let application = RoleApplication::first_where(RoleApplication::applicant_id.eq(applicant.id))
        .await?
        .unwrap();
    assert_eq!(application.status, InstanceStatus::Rejected);

    Ok(())
}

#[laravel::test]
async fn withdraw_withdraws_application(app: Application) -> laravel::Result<()> {
    let applicant = User::factory().create().await?;
    let _approver = support::admin().await?;
    let role = applicable_role("withdraw_role").await?;

    submit(&app, &applicant, role.id).await;

    let application = RoleApplication::first_where(RoleApplication::applicant_id.eq(applicant.id))
        .await?
        .unwrap();

    app.post(format!("/approvals/{}/withdraw", application.id))
        .acting_as(&applicant)
        .await
        .assert_redirect();

    let application = RoleApplication::find_or_fail(application.id).await?;
    assert_eq!(application.status, InstanceStatus::Withdrawn);

    Ok(())
}

#[laravel::test]
async fn non_assignee_cannot_approve(app: Application) -> laravel::Result<()> {
    let applicant = User::factory().create().await?;
    let approver = support::admin().await?;
    let intruder = User::factory().create().await?;
    let role = applicable_role("intruder_role").await?;

    submit(&app, &applicant, role.id).await;

    let task = pending_task(approver.id).await;

    app.post(format!("/approval-tasks/{}/approve", task.id))
        .acting_as(&intruder)
        .form([("comment", "越权")])
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn revoke_expired_roles_removes_expired_grants(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let role = applicable_role("revoke_role").await?;

    rbac::grant_roles(&user, &[role.id], laravel::now().plus(1.days()).into()).await?;
    app.assert_database_has("role_user", json!({ "user_id": user.id, "role_id": role.id }))
        .await;

    app.travel(2.days());

    let count = rbac::revoke_expired_roles().await?;
    assert_eq!(count, 1);

    app.assert_database_missing("role_user", json!({ "user_id": user.id, "role_id": role.id }))
        .await;

    Ok(())
}

#[laravel::test]
async fn grant_roles_updates_expired_membership(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let role = applicable_role("grant_update_role").await?;

    rbac::grant_roles(&user, &[role.id], laravel::now().plus(1.days()).into()).await?;
    app.travel(2.days());

    // 授权已过期，再次授予同一角色应更新到期时间而非 attach 撞唯一约束
    rbac::grant_roles(&user, &[role.id], laravel::now().plus(30.days()).into()).await?;

    let membership = user.roles().joined().find(role.id).await?.unwrap();
    assert!(membership.join.expires_at.is_some());

    Ok(())
}

#[laravel::test]
async fn grant_roles_skips_active_membership(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let role = applicable_role("grant_skip_role").await?;

    // 永久授予
    user.roles().attach(&role).await?;

    // 再次授予应跳过，保持永久（不降级为临时）
    rbac::grant_roles(&user, &[role.id], laravel::now().plus(30.days()).into()).await?;

    let membership = user.roles().joined().find(role.id).await?.unwrap();
    assert!(membership.join.expires_at.is_none());

    Ok(())
}

#[laravel::test]
async fn show_lists_pending_node_approvers(app: Application) -> laravel::Result<()> {
    let applicant = User::factory().create().await?;
    let _approver = support::admin().await?;
    let _second = create!(User::factory() {
        username: "second_approver",
    })
    .await?;

    let definition = create!(WorkflowDefinition {
        name: "测试流程",
        code: "show_nodes",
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
        approver_type: NodeApproverType::User,
        approver_value: Some(r#"["second_approver"]"#.to_owned()),
        sign_type: SignType::Any,
    })
    .await?;

    let role = applicable_role("show_nodes_role").await?;
    update!(Role::query().filter(Role::id.eq(role.id)) {
        approval_workflow_id: Some(definition.id),
    })
    .await?;

    let role_id = role.id.to_string();
    app.post("/approvals")
        .acting_as(&applicant)
        .form([
            ("role_ids[]", role_id.as_str()),
            ("duration", "month1"),
            ("reason", "需要"),
        ])
        .await
        .assert_redirect();

    let application = RoleApplication::first_where(RoleApplication::applicant_id.eq(applicant.id))
        .await?
        .unwrap();

    app.get(format!("/approvals/{}", application.id))
        .acting_as(&applicant)
        .await
        .assert_inertia()
        .component("Approvals/Show")
        .has_count("nodes", 2)
        .satisfies("nodes.1.assignees", |assignees: Vec<String>| !assignees.is_empty());

    Ok(())
}

#[laravel::test]
async fn show_is_restricted_to_applicant_and_assignees(app: Application) -> laravel::Result<()> {
    let applicant = User::factory().create().await?;
    let admin = support::admin().await?;
    let assignee = create!(User::factory() { username: "assignee_only" }).await?;

    let definition = create!(WorkflowDefinition { name: "测试流程", code: "show_access" }).await?;
    create!(WorkflowNode {
        workflow_definition_id: definition.id,
        name: "唯一审批",
        sort_order: 1,
        approver_type: NodeApproverType::User,
        approver_value: Some(r#"["assignee_only"]"#.to_owned()),
        sign_type: SignType::Any,
    })
    .await?;

    let role = applicable_role("show_access_role").await?;
    update!(Role::query().filter(Role::id.eq(role.id)) {
        approval_workflow_id: Some(definition.id),
    })
    .await?;

    submit(&app, &applicant, role.id).await;

    let application =
        RoleApplication::first_where(RoleApplication::applicant_id.eq(applicant.id)).await?.unwrap();
    let url = format!("/approvals/{}", application.id);

    // 申请人本人可查看
    app.get(&url).acting_as(&applicant).await.assert_inertia().component("Approvals/Show");

    // 该单实际的审批人（被指派人）可查看
    app.get(&url).acting_as(&assignee).await.assert_inertia().component("Approvals/Show");

    // 拥有审批权限但不是该单审批人的用户（超级管理员）不可查看
    app.get(&url).acting_as(&admin).await.assert_forbidden();

    Ok(())
}
