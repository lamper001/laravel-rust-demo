use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::actions::audit;
use crate::http::handlers::user_options::available_users;
use crate::models::{Permission, Role, User, WorkflowDefinition, WorkflowNode};

#[laravel::input]
#[validate(authenticated)]
pub struct StoreWorkflow {
    #[validate(required.message("请输入流程名称。"), max_length(255))]
    pub name: String,
    #[validate(
        required.message("请输入流程标识。"),
        max_length(100),
        unique(WorkflowDefinition::code).message("该流程标识已存在。"),
    )]
    pub code: String,
    pub description: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateWorkflow {
    #[validate(required.message("请输入流程名称。"), max_length(255))]
    pub name: String,
    #[validate(
        required.message("请输入流程标识。"),
        max_length(100),
        unique(WorkflowDefinition::code, ignore = route("workflow_definition")).message("该流程标识已存在。"),
    )]
    pub code: String,
    pub description: Option<String>,
    #[serde(default)]
    pub is_active: bool,
}

pub async fn index() -> laravel::Result<Page> {
    let workflows = WorkflowDefinition::query()
        .filter(WorkflowDefinition::not_deleted())
        .order_by(WorkflowDefinition::id)
        .get()
        .await?;

    Ok(inertia::render("Admin/Workflows/Index", props! { workflows }))
}

pub async fn create() -> Page {
    inertia::render("Admin/Workflows/Create", ())
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    form: ValidRequest<StoreWorkflow>,
) -> laravel::Result<Redirect> {
    let workflow = create!(WorkflowDefinition {
        name: &form.name,
        code: &form.code,
        description: form.description.as_deref(),
    })
    .await?;

    audit::record(
        &actor,
        "workflows.create",
        Some("WorkflowDefinition"),
        Some(workflow.id.to_string()),
        format!("创建流程 {}", workflow.name),
        form.request(),
    )
    .await?;

    Ok(Redirect::to("/admin/workflows"))
}

pub async fn edit(workflow: WorkflowDefinition) -> laravel::Result<Page> {
    let nodes = WorkflowNode::query()
        .filter(WorkflowNode::workflow_definition_id.eq(workflow.id))
        .order_by(WorkflowNode::sort_order)
        .order_by(WorkflowNode::id)
        .get()
        .await?;

    let users = available_users().await?;

    let permissions: Vec<Permission> = Permission::query()
        .filter(Permission::not_deleted())
        .order_by(Permission::id)
        .get()
        .await?;

    let roles: Vec<Role> = Role::query()
        .filter(Role::not_deleted() & Role::is_system.eq(false))
        .order_by(Role::id)
        .get()
        .await?;

    Ok(inertia::render(
        "Admin/Workflows/Edit",
        props! { workflow, nodes, users, permissions, roles },
    ))
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    workflow: WorkflowDefinition,
    form: ValidRequest<UpdateWorkflow>,
) -> laravel::Result<Redirect> {
    update!(WorkflowDefinition::query().filter(WorkflowDefinition::id.eq(workflow.id)) {
        name: &form.name,
        code: &form.code,
        description: form.description.as_deref(),
        is_active: form.is_active,
    })
    .await?;

    audit::record(
        &actor,
        "workflows.update",
        Some("WorkflowDefinition"),
        Some(workflow.id.to_string()),
        format!("更新流程 {}", form.name),
        form.request(),
    )
    .await?;

    inertia::flash("toast", "流程已更新。")?;

    Ok(Redirect::back())
}

pub async fn destroy(
    Authenticated(actor): Authenticated<User>,
    mut workflow: WorkflowDefinition,
    request: Request,
) -> laravel::Result<Redirect> {
    let description = format!("删除流程 {}", workflow.name);

    update!(workflow {
        deleted_at: Some(laravel::now())
    })
    .await?;

    audit::record(
        &actor,
        "workflows.delete",
        Some("WorkflowDefinition"),
        Some(workflow.id.to_string()),
        description,
        &request,
    )
    .await?;

    inertia::flash("toast", "流程已删除。")?;

    Ok(Redirect::to("/admin/workflows"))
}
