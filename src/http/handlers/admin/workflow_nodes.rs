use laravel::auth::Authenticated;
use laravel::inertia;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::models::{NodeApproverType, SignType, User, WorkflowDefinition, WorkflowNode};

#[laravel::input]
#[validate(authenticated)]
pub struct StoreNode {
    #[validate(required.message("请输入节点名称。"), max_length(255))]
    pub name: String,
    pub approver_type: NodeApproverType,
    pub approver_value: Option<String>,
    pub sign_type: SignType,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateNode {
    #[validate(required.message("请输入节点名称。"), max_length(255))]
    pub name: String,
    pub approver_type: NodeApproverType,
    pub approver_value: Option<String>,
    pub sign_type: SignType,
}

pub async fn store(
    Authenticated(_actor): Authenticated<User>,
    workflow: WorkflowDefinition,
    form: ValidRequest<StoreNode>,
) -> laravel::Result<Redirect> {
    let approver_value = normalize_approver_value(form.approver_type, &form.approver_value)?;

    let max: Option<i64> = WorkflowNode::query()
        .filter(WorkflowNode::workflow_definition_id.eq(workflow.id))
        .max(WorkflowNode::sort_order)
        .await?;

    create!(WorkflowNode {
        workflow_definition_id: workflow.id,
        name: &form.name,
        sort_order: max.map_or(1, |order| order + 1),
        approver_type: form.approver_type,
        approver_value,
        sign_type: form.sign_type,
    })
    .await?;

    inertia::flash("toast", "节点已添加。")?;

    Ok(Redirect::back())
}

pub async fn update(
    Authenticated(_actor): Authenticated<User>,
    node: WorkflowNode,
    form: ValidRequest<UpdateNode>,
) -> laravel::Result<Redirect> {
    let approver_value = normalize_approver_value(form.approver_type, &form.approver_value)?;

    update!(WorkflowNode::query().filter(WorkflowNode::id.eq(node.id)) {
        name: &form.name,
        approver_type: form.approver_type,
        approver_value,
        sign_type: form.sign_type,
    })
    .await?;

    inertia::flash("toast", "节点已更新。")?;

    Ok(Redirect::back())
}

pub async fn destroy(Authenticated(_actor): Authenticated<User>, node: WorkflowNode) -> laravel::Result<Redirect> {
    node.delete().await?;

    inertia::flash("toast", "节点已删除。")?;

    Ok(Redirect::back())
}

fn normalize_approver_value(
    approver_type: NodeApproverType,
    value: &Option<String>,
) -> laravel::Result<Option<String>> {
    let value = value.as_deref().filter(|text| !text.is_empty()).map(str::to_owned);

    if approver_type != NodeApproverType::SuperAdmin && value.is_none() {
        laravel::abort!(422, "请填写审批人规则值。");
    }

    Ok(if approver_type == NodeApproverType::SuperAdmin {
        None
    } else {
        value
    })
}
