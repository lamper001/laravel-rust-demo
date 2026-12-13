use std::collections::HashSet;

use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};

use crate::actions::audit;
use crate::models::{Menu, MenuPolicy, Permission, User};

#[laravel::input]
#[validate(authenticated)]
pub struct StoreMenu {
    #[validate(required.message("请输入菜单名称。"), max_length(255))]
    pub title: String,
    #[validate(
        required.message("请输入菜单标识。"),
        max_length(100),
        unique(Menu::code).message("该菜单标识已存在。"),
    )]
    pub code: String,
    #[validate(required.message("请输入菜单路径。"), max_length(255))]
    pub path: String,
    #[validate(exists(Menu::id, filter = Menu::deleted_at.is_null()).message("请选择有效的父菜单。"))]
    pub parent_id: Option<i64>,
    #[validate(exists(Permission::code, filter = Permission::deleted_at.is_null()).message("请选择有效的权限标识。"))]
    pub permission_code: Option<String>,
    pub icon: Option<String>,
    #[validate(min_value(0))]
    pub sort_order: i64,
    #[serde(default)]
    pub is_visible: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateMenu {
    #[validate(required.message("请输入菜单名称。"), max_length(255))]
    pub title: String,
    #[validate(
        required.message("请输入菜单标识。"),
        max_length(100),
        unique(Menu::code, ignore = route("menu")).message("该菜单标识已存在。"),
    )]
    pub code: String,
    #[validate(required.message("请输入菜单路径。"), max_length(255))]
    pub path: String,
    #[validate(exists(Menu::id, filter = Menu::deleted_at.is_null()).message("请选择有效的父菜单。"))]
    pub parent_id: Option<i64>,
    #[validate(exists(Permission::code, filter = Permission::deleted_at.is_null()).message("请选择有效的权限标识。"))]
    pub permission_code: Option<String>,
    pub icon: Option<String>,
    #[validate(min_value(0))]
    pub sort_order: i64,
    #[serde(default)]
    pub is_visible: bool,
}

pub async fn index(Authenticated(actor): Authenticated<User>) -> laravel::Result<Page> {
    actor.authorize(MenuPolicy::view_any, ()).await?;

    let menus: Vec<Menu> = Menu::query()
        .filter(Menu::not_deleted())
        .order_by(Menu::sort_order)
        .order_by(Menu::id)
        .get()
        .await?;

    Ok(inertia::render("Admin/Menus/Index", props! { menus }))
}

pub async fn create(Authenticated(actor): Authenticated<User>) -> laravel::Result<Page> {
    actor.authorize(MenuPolicy::create, ()).await?;

    let parent_options: Vec<Menu> = Menu::query()
        .filter(Menu::not_deleted())
        .order_by(Menu::sort_order)
        .order_by(Menu::id)
        .get()
        .await?;
    let permission_options = permission_options().await?;

    Ok(inertia::render(
        "Admin/Menus/Create",
        props! { parentOptions => parent_options, permissionOptions => permission_options },
    ))
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    form: ValidRequest<StoreMenu>,
) -> laravel::Result<Redirect> {
    actor.authorize(MenuPolicy::create, ()).await?;

    db::transaction(async |_| {
        let menu = create!(Menu {
            title: &form.title,
            code: &form.code,
            path: &form.path,
            parent_id: form.parent_id,
            permission_code: form.permission_code.as_deref(),
            icon: form.icon.as_deref(),
            sort_order: form.sort_order,
            is_visible: form.is_visible,
        })
        .await?;

        audit::record(
            &actor,
            "menus.create",
            Some("Menu"),
            Some(menu.id.to_string()),
            format!("创建菜单 {}", menu.title),
            form.request(),
        )
        .await?;

        Ok(())
    })
    .await?;

    inertia::flash("toast", "菜单创建成功。")?;

    Ok(Redirect::to("/admin/menus"))
}

pub async fn edit(Authenticated(actor): Authenticated<User>, menu: Menu) -> laravel::Result<Page> {
    actor.authorize(MenuPolicy::update, &menu).await?;

    let parent_options: Vec<Menu> = Menu::query()
        .filter(Menu::not_deleted() & Menu::id.ne(menu.id))
        .order_by(Menu::sort_order)
        .order_by(Menu::id)
        .get()
        .await?;
    let permission_options = permission_options().await?;

    Ok(inertia::render(
        "Admin/Menus/Edit",
        props! { menu, parentOptions => parent_options, permissionOptions => permission_options },
    ))
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    mut menu: Menu,
    form: ValidRequest<UpdateMenu>,
) -> laravel::Result<Redirect> {
    actor.authorize(MenuPolicy::update, &menu).await?;
    ensure_no_cycle(&menu, form.parent_id).await?;

    db::transaction(async |_| {
        update!(menu {
            title: &form.title,
            code: &form.code,
            path: &form.path,
            parent_id: form.parent_id,
            permission_code: form.permission_code.as_deref(),
            icon: form.icon.as_deref(),
            sort_order: form.sort_order,
            is_visible: form.is_visible,
        })
        .await?;

        audit::record(
            &actor,
            "menus.update",
            Some("Menu"),
            Some(menu.id.to_string()),
            format!("编辑菜单 {}", menu.title),
            form.request(),
        )
        .await?;

        Ok(())
    })
    .await?;

    inertia::flash("toast", "菜单更新成功。")?;

    Ok(Redirect::back())
}

pub async fn destroy(
    Authenticated(actor): Authenticated<User>,
    mut menu: Menu,
    request: Request,
) -> laravel::Result<Redirect> {
    actor.authorize(MenuPolicy::delete, &menu).await?;

    db::transaction(async move |_| {
        let description = format!("删除菜单 {}", menu.title);
        let menu_id = menu.id.to_string();
        update!(menu {
            deleted_at: Some(laravel::now())
        })
        .await?;

        audit::record(
            &actor,
            "menus.delete",
            Some("Menu"),
            Some(menu_id),
            description,
            &request,
        )
        .await?;

        Ok(())
    })
    .await?;

    inertia::flash("toast", "菜单删除成功。")?;

    Ok(Redirect::to("/admin/menus"))
}

async fn permission_options() -> laravel::Result<Vec<Permission>> {
    let permissions: Vec<Permission> = Permission::query()
        .filter(Permission::not_deleted())
        .order_by(Permission::id)
        .get()
        .await?;

    Ok(permissions)
}

async fn ensure_no_cycle(menu: &Menu, parent_id: Option<i64>) -> laravel::Result<()> {
    let Some(mut current) = parent_id else {
        return Ok(());
    };

    if current == menu.id {
        invalid!(parent_id => "父菜单不能是自己。");
    }

    let mut visited = HashSet::new();

    while visited.insert(current) {
        let Some(parent) = Menu::find(current).await? else {
            break;
        };

        if parent.id == menu.id {
            invalid!(parent_id => "父菜单不能是自己的子菜单。");
        }

        let Some(next) = parent.parent_id else {
            break;
        };
        current = next;
    }

    Ok(())
}
