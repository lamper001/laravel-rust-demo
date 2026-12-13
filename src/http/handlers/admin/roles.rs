use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::{Relation, create, update};
use laravel::prelude::*;
use laravel::validation::ValidRequest;
use serde::Serialize;

use crate::actions::{audit, rbac};
use crate::models::{Permission, Role, RolePolicy, User, WorkflowDefinition};

#[laravel::query]
#[derive(Serialize)]
pub struct Filters {
    #[validate(max_length(100))]
    pub search: Option<String>,
    #[validate(one_of("name", "code", "id"))]
    pub sort: Option<String>,
    #[validate(one_of("asc", "desc"))]
    pub direction: Option<String>,
    #[default = 1]
    #[validate(min_value(1))]
    pub page: u32,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreRole {
    #[validate(required.message("请输入角色名称。"), max_length(255))]
    pub name: String,
    #[validate(
        required.message("请输入角色标识。"),
        max_length(100),
        unique(Role::code).message("该角色标识已存在。"),
    )]
    pub code: String,
    pub description: Option<String>,
    #[serde(default)]
    pub approval_workflow_id: Option<i64>,
    #[serde(default)]
    #[validate(each(exists(Permission::id, filter = Permission::deleted_at.is_null())))]
    pub permission_ids: Vec<i64>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateRole {
    #[validate(required.message("请输入角色名称。"), max_length(255))]
    pub name: String,
    #[validate(
        required.message("请输入角色标识。"),
        max_length(100),
        unique(Role::code, ignore = route("role")).message("该角色标识已存在。"),
    )]
    pub code: String,
    pub description: Option<String>,
    #[serde(default)]
    pub approval_workflow_id: Option<i64>,
    #[serde(default)]
    #[validate(each(exists(Permission::id, filter = Permission::deleted_at.is_null())))]
    pub permission_ids: Vec<i64>,
}

pub async fn index(Authenticated(actor): Authenticated<User>, Query(filters): Query<Filters>) -> laravel::Result<Page> {
    actor.authorize(RolePolicy::view_any, ()).await?;

    let search = filters
        .search
        .as_ref()
        .map(|term| Role::name.contains(term) | Role::code.contains(term));
    let query = Role::query().filter(Role::not_deleted()).filter(search);
    let sort = filters.sort.as_deref().unwrap_or("id");
    let direction = filters.direction.as_deref().unwrap_or("desc");

    let query = match (sort, direction) {
        ("name", "asc") => query.order_by(Role::name).order_by(Role::id),
        ("name", _) => query.order_by(Role::name.desc()).order_by(Role::id.desc()),
        ("code", "asc") => query.order_by(Role::code).order_by(Role::id),
        ("code", _) => query.order_by(Role::code.desc()).order_by(Role::id.desc()),
        ("id", "asc") => query.order_by(Role::id),
        _ => query.order_by(Role::id.desc()),
    };

    let roles = query.paginate(15).await?.appends(&filters);

    Ok(inertia::render("Admin/Roles/Index", props! { roles, filters }))
}

pub async fn create(Authenticated(actor): Authenticated<User>) -> laravel::Result<Page> {
    actor.authorize(RolePolicy::create, ()).await?;

    let permissions: Vec<Permission> = Permission::query()
        .filter(Permission::not_deleted())
        .order_by(Permission::id)
        .get()
        .await?;

    let workflows: Vec<WorkflowDefinition> = WorkflowDefinition::query()
        .filter(WorkflowDefinition::not_deleted())
        .order_by(WorkflowDefinition::id)
        .get()
        .await?;

    Ok(inertia::render("Admin/Roles/Create", props! { permissions, workflows }))
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    form: ValidRequest<StoreRole>,
) -> laravel::Result<Redirect> {
    actor.authorize(RolePolicy::create, ()).await?;

    db::transaction(async |_| {
        let role = create!(Role {
            name: &form.name,
            code: &form.code,
            description: form.description.as_deref(),
            approval_workflow_id: form.approval_workflow_id,
        })
        .await?;

        rbac::assign_permissions(&role, &form.permission_ids).await?;

        audit::record(
            &actor,
            "roles.create",
            Some("Role"),
            Some(role.id.to_string()),
            format!("创建角色 {}", role.name),
            form.request(),
        )
        .await?;

        Ok(())
    })
    .await?;

    inertia::flash("toast", "角色创建成功。")?;

    Ok(Redirect::to("/admin/roles"))
}

pub async fn edit(Authenticated(actor): Authenticated<User>, mut role: Role) -> laravel::Result<Page> {
    actor.authorize(RolePolicy::update, &role).await?;
    role.load(Role::permissions.query(|permissions| permissions.filter(Permission::not_deleted())))
        .await?;

    let permissions: Vec<Permission> = Permission::query()
        .filter(Permission::not_deleted())
        .order_by(Permission::id)
        .get()
        .await?;

    let workflows: Vec<WorkflowDefinition> = WorkflowDefinition::query()
        .filter(WorkflowDefinition::not_deleted())
        .order_by(WorkflowDefinition::id)
        .get()
        .await?;

    Ok(inertia::render(
        "Admin/Roles/Edit",
        props! { role, permissions, workflows },
    ))
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    mut role: Role,
    form: ValidRequest<UpdateRole>,
) -> laravel::Result<Redirect> {
    actor.authorize(RolePolicy::update, &role).await?;

    db::transaction(async |_| {
        update!(role {
            name: &form.name,
            code: &form.code,
            description: form.description.as_deref(),
            approval_workflow_id: form.approval_workflow_id,
        })
        .await?;

        rbac::assign_permissions(&role, &form.permission_ids).await?;

        audit::record(
            &actor,
            "roles.update",
            Some("Role"),
            Some(role.id.to_string()),
            format!("编辑角色 {}", role.name),
            form.request(),
        )
        .await?;

        Ok(())
    })
    .await?;

    inertia::flash("toast", "角色更新成功。")?;

    Ok(Redirect::back())
}

pub async fn destroy(
    Authenticated(actor): Authenticated<User>,
    mut role: Role,
    request: Request,
) -> laravel::Result<Redirect> {
    actor.authorize(RolePolicy::delete, &role).await?;

    db::transaction(async move |_| {
        let description = format!("删除角色 {}", role.name);
        let role_id = role.id.to_string();
        update!(role {
            deleted_at: Some(laravel::now())
        })
        .await?;

        audit::record(
            &actor,
            "roles.delete",
            Some("Role"),
            Some(role_id),
            description,
            &request,
        )
        .await?;

        Ok(())
    })
    .await?;

    inertia::flash("toast", "角色删除成功。")?;

    Ok(Redirect::to("/admin/roles"))
}
