use laravel::db::seeder;
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::{Menu, NodeApproverType, Permission, Role, SignType, WorkflowDefinition, WorkflowNode};

const PERMISSIONS: &[(&str, &str, Option<&str>)] = &[
    ("用户管理", "users", None),
    ("查看用户", "users.view", Some("users")),
    ("创建用户", "users.create", Some("users")),
    ("编辑用户", "users.update", Some("users")),
    ("删除用户", "users.delete", Some("users")),
    ("分配角色", "users.assign_roles", Some("users")),
    ("启停用户", "users.toggle_status", Some("users")),
    ("重置密码", "users.reset_password", Some("users")),
    ("踢下线", "users.kick", Some("users")),
    ("批量操作用户", "users.bulk", Some("users")),
    ("角色管理", "roles", None),
    ("查看角色", "roles.view", Some("roles")),
    ("创建角色", "roles.create", Some("roles")),
    ("编辑角色", "roles.update", Some("roles")),
    ("删除角色", "roles.delete", Some("roles")),
    ("分配权限", "roles.assign_permissions", Some("roles")),
    ("权限管理", "permissions", None),
    ("查看权限", "permissions.view", Some("permissions")),
    ("创建权限", "permissions.create", Some("permissions")),
    ("编辑权限", "permissions.update", Some("permissions")),
    ("删除权限", "permissions.delete", Some("permissions")),
    ("菜单管理", "menus", None),
    ("查看菜单", "menus.view", Some("menus")),
    ("创建菜单", "menus.create", Some("menus")),
    ("编辑菜单", "menus.update", Some("menus")),
    ("删除菜单", "menus.delete", Some("menus")),
    ("枚举管理", "enums", None),
    ("查看枚举", "enums.view", Some("enums")),
    ("创建枚举", "enums.create", Some("enums")),
    ("编辑枚举", "enums.update", Some("enums")),
    ("删除枚举", "enums.delete", Some("enums")),
    ("任务队列", "jobs", None),
    ("查看任务", "jobs.view", Some("jobs")),
    ("删除任务", "jobs.delete", Some("jobs")),
    ("定时任务", "schedule", None),
    ("查看定时任务", "schedule.view", Some("schedule")),
    ("运行定时任务", "schedule.run", Some("schedule")),
    ("缓存", "cache", None),
    ("查看缓存", "cache.view", Some("cache")),
    ("清空缓存", "cache.clear", Some("cache")),
    ("日志", "logs", None),
    ("查看操作日志", "audit_logs.view", Some("logs")),
    ("查看登录日志", "login_logs.view", Some("logs")),
    ("权限申请", "approvals", None),
    ("查看权限申请", "approvals.view", Some("approvals")),
    ("发起权限申请", "approvals.apply", Some("approvals")),
    ("审批权限申请", "approvals.approve", Some("approvals")),
    ("管理审批流程", "approvals.manage", Some("approvals")),
];

const MENUS: &[(&str, &str, &str, Option<&str>, i64)] = &[
    ("dashboard", "首页", "/dashboard", None, 0),
    ("system_group", "系统管理", "/admin", None, 10),
    ("users", "用户管理", "/admin/users", Some("users.view"), 11),
    ("roles", "角色管理", "/admin/roles", Some("roles.view"), 12),
    (
        "permissions",
        "权限管理",
        "/admin/permissions",
        Some("permissions.view"),
        13,
    ),
    ("menus", "菜单管理", "/admin/menus", Some("menus.view"), 14),
    ("enums", "枚举管理", "/admin/enums", Some("enums.view"), 15),
    ("jobs", "任务队列", "/admin/jobs", Some("jobs.view"), 16),
    (
        "scheduled_tasks",
        "定时任务",
        "/admin/scheduled-tasks",
        Some("schedule.view"),
        17,
    ),
    ("cache", "缓存管理", "/admin/cache", Some("cache.view"), 18),
    (
        "audit_logs",
        "操作日志",
        "/admin/audit-logs",
        Some("audit_logs.view"),
        19,
    ),
    (
        "login_logs",
        "登录日志",
        "/admin/login-logs",
        Some("login_logs.view"),
        20,
    ),
    ("approvals", "权限申请", "/approvals", None, 5),
    (
        "approval_tasks",
        "审批中心",
        "/approval-tasks",
        Some("approvals.approve"),
        6,
    ),
    (
        "workflows",
        "流程配置",
        "/admin/workflows",
        Some("approvals.manage"),
        21,
    ),
];

#[seeder]
pub async fn rbac() -> laravel::Result<()> {
    ensure_role("超级管理员", "super_admin").await?;
    ensure_demo_roles().await?;

    for &(name, code, parent_code) in PERMISSIONS {
        ensure_permission(name, code, parent_code).await?;
    }

    for &(code, title, path, permission_code, sort_order) in MENUS {
        ensure_menu(code, title, path, permission_code, sort_order).await?;
    }

    let group = Menu::first_where(Menu::code.eq("system_group")).await?.or_abort(500)?;

    for code in [
        "users",
        "roles",
        "permissions",
        "menus",
        "enums",
        "jobs",
        "scheduled_tasks",
        "cache",
        "audit_logs",
        "login_logs",
        "workflows",
    ] {
        update!(Menu::query().filter(Menu::code.eq(code)) {
            parent_id: Some(group.id),
        })
        .await?;
    }

    let super_admin = Role::first_where(Role::code.eq("super_admin")).await?.or_abort(500)?;
    let permissions: Vec<Permission> = Permission::query().get().await?;
    let permission_ids: Vec<i64> = permissions.iter().map(|permission| permission.id).collect();

    super_admin.permissions().sync(&permission_ids).await?;

    ensure_approval_workflow().await?;

    Ok(())
}

async fn ensure_role(name: &str, code: &str) -> laravel::Result<()> {
    if Role::first_where(Role::code.eq(code)).await?.is_some() {
        return Ok(());
    }

    create!(Role {
        name,
        code,
        description: None::<String>,
        is_system: true,
    })
    .await?;

    Ok(())
}

async fn ensure_demo_roles() -> laravel::Result<()> {
    for (name, code, permission) in [
        ("运营", "operator", "users.view"),
        ("财务", "finance", "audit_logs.view"),
        ("编辑", "editor", "menus.view"),
    ] {
        if Role::first_where(Role::code.eq(code)).await?.is_some() {
            continue;
        }

        let role = create!(Role {
            name,
            code,
            description: None::<String>,
            is_system: false,
        })
        .await?;

        if let Some(permission) = Permission::first_where(Permission::code.eq(permission)).await? {
            role.permissions().attach(&permission).await?;
        }
    }

    Ok(())
}

async fn ensure_permission(name: &str, code: &str, parent_code: Option<&str>) -> laravel::Result<()> {
    if Permission::first_where(Permission::code.eq(code)).await?.is_some() {
        return Ok(());
    }

    let parent_id = match parent_code {
        Some(parent_code) => Permission::first_where(Permission::code.eq(parent_code))
            .await?
            .map(|parent| parent.id),
        None => None,
    };

    create!(Permission {
        parent_id,
        name,
        code,
        description: None::<String>,
        is_system: true,
    })
    .await?;

    Ok(())
}

async fn ensure_menu(
    code: &str,
    title: &str,
    path: &str,
    permission_code: Option<&str>,
    sort_order: i64,
) -> laravel::Result<()> {
    if let Some(menu) = Menu::first_where(Menu::code.eq(code)).await? {
        update!(Menu::query().filter(Menu::id.eq(menu.id)) {
            title: title.to_owned(),
            path: path.to_owned(),
            permission_code: permission_code.map(str::to_owned),
            sort_order,
        })
        .await?;
        return Ok(());
    }

    create!(Menu {
        parent_id: None::<i64>,
        title,
        code,
        path,
        icon: None::<String>,
        sort_order,
        permission_code: permission_code.map(str::to_owned),
        is_visible: true,
        is_system: true,
    })
    .await?;

    Ok(())
}

async fn ensure_approval_workflow() -> laravel::Result<()> {
    if WorkflowDefinition::first_where(WorkflowDefinition::code.eq("role_application_default"))
        .await?
        .is_some()
    {
        return Ok(());
    }

    let definition = create!(WorkflowDefinition {
        name: "权限申请-默认",
        code: "role_application_default",
        description: Some("单级审批：由持有 approvals.approve 权限者审批".to_owned()),
    })
    .await?;

    create!(WorkflowNode {
        workflow_definition_id: definition.id,
        name: "一级审批",
        sort_order: 1,
        approver_type: NodeApproverType::Permission,
        approver_value: Some("approvals.approve".to_owned()),
        sign_type: SignType::Any,
    })
    .await?;

    Ok(())
}
