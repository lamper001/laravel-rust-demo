use std::collections::HashSet;

use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};

use crate::actions::audit;
use crate::models::{Permission, PermissionPolicy, User};

#[laravel::input]
#[validate(authenticated)]
pub struct StorePermission {
    #[validate(required.message("请输入权限名称。"), max_length(255))]
    pub name: String,
    #[validate(
        required.message("请输入权限标识。"),
        max_length(100),
        unique(Permission::code).message("该权限标识已存在。"),
    )]
    pub code: String,
    #[validate(exists(Permission::id, filter = Permission::deleted_at.is_null()).message("请选择有效的父权限。"))]
    pub parent_id: Option<i64>,
    pub description: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdatePermission {
    #[validate(required.message("请输入权限名称。"), max_length(255))]
    pub name: String,
    #[validate(
        required.message("请输入权限标识。"),
        max_length(100),
        unique(Permission::code, ignore = route("permission")).message("该权限标识已存在。"),
    )]
    pub code: String,
    #[validate(exists(Permission::id, filter = Permission::deleted_at.is_null()).message("请选择有效的父权限。"))]
    pub parent_id: Option<i64>,
    pub description: Option<String>,
}

pub async fn index(Authenticated(actor): Authenticated<User>) -> laravel::Result<Page> {
    actor.authorize(PermissionPolicy::view_any, ()).await?;

    let permissions: Vec<Permission> = Permission::query()
        .filter(Permission::not_deleted())
        .order_by(Permission::id)
        .get()
        .await?;

    Ok(inertia::render("Admin/Permissions/Index", props! { permissions }))
}

pub async fn create(Authenticated(actor): Authenticated<User>) -> laravel::Result<Page> {
    actor.authorize(PermissionPolicy::create, ()).await?;

    let parent_options: Vec<Permission> = Permission::query()
        .filter(Permission::not_deleted())
        .order_by(Permission::id)
        .get()
        .await?;

    Ok(inertia::render(
        "Admin/Permissions/Create",
        props! { parentOptions => parent_options },
    ))
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    form: ValidRequest<StorePermission>,
) -> laravel::Result<Redirect> {
    actor.authorize(PermissionPolicy::create, ()).await?;

    db::transaction(async |_| {
        let permission = create!(Permission {
            name: &form.name,
            code: &form.code,
            parent_id: form.parent_id,
            description: form.description.as_deref(),
        })
        .await?;

        audit::record(
            &actor,
            "permissions.create",
            Some("Permission"),
            Some(permission.id.to_string()),
            format!("创建权限 {}", permission.code),
            form.request(),
        )
        .await?;

        Ok(())
    })
    .await?;

    inertia::flash("toast", "权限创建成功。")?;

    Ok(Redirect::to("/admin/permissions"))
}

pub async fn edit(Authenticated(actor): Authenticated<User>, permission: Permission) -> laravel::Result<Page> {
    actor.authorize(PermissionPolicy::update, &permission).await?;

    let parent_options: Vec<Permission> = Permission::query()
        .filter(Permission::not_deleted() & Permission::id.ne(permission.id))
        .order_by(Permission::id)
        .get()
        .await?;

    Ok(inertia::render(
        "Admin/Permissions/Edit",
        props! { permission, parentOptions => parent_options },
    ))
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    mut permission: Permission,
    form: ValidRequest<UpdatePermission>,
) -> laravel::Result<Redirect> {
    actor.authorize(PermissionPolicy::update, &permission).await?;
    ensure_no_cycle(&permission, form.parent_id).await?;

    db::transaction(async |_| {
        update!(permission {
            name: &form.name,
            code: &form.code,
            parent_id: form.parent_id,
            description: form.description.as_deref(),
        })
        .await?;

        audit::record(
            &actor,
            "permissions.update",
            Some("Permission"),
            Some(permission.id.to_string()),
            format!("编辑权限 {}", permission.code),
            form.request(),
        )
        .await?;

        Ok(())
    })
    .await?;

    inertia::flash("toast", "权限更新成功。")?;

    Ok(Redirect::back())
}

pub async fn destroy(
    Authenticated(actor): Authenticated<User>,
    mut permission: Permission,
    request: Request,
) -> laravel::Result<Redirect> {
    actor.authorize(PermissionPolicy::delete, &permission).await?;

    db::transaction(async move |_| {
        let description = format!("删除权限 {}", permission.code);
        let permission_id = permission.id.to_string();
        update!(permission {
            deleted_at: Some(laravel::now())
        })
        .await?;

        audit::record(
            &actor,
            "permissions.delete",
            Some("Permission"),
            Some(permission_id),
            description,
            &request,
        )
        .await?;

        Ok(())
    })
    .await?;

    inertia::flash("toast", "权限删除成功。")?;

    Ok(Redirect::to("/admin/permissions"))
}

async fn ensure_no_cycle(permission: &Permission, parent_id: Option<i64>) -> laravel::Result<()> {
    let Some(mut current) = parent_id else {
        return Ok(());
    };

    if current == permission.id {
        invalid!(parent_id => "父权限不能是自己。");
    }

    let mut visited = HashSet::new();

    while visited.insert(current) {
        let Some(parent) = Permission::find(current).await? else {
            break;
        };

        if parent.id == permission.id {
            invalid!(parent_id => "父权限不能是自己的子权限。");
        }

        let Some(next) = parent.parent_id else {
            break;
        };
        current = next;
    }

    Ok(())
}
