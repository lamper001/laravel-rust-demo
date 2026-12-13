use laravel::auth::{Access, policy};
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::User;

#[model]
pub struct Menu {
    pub id: i64,
    pub parent_id: Option<i64>,
    pub title: String,
    pub code: String,
    pub path: String,
    pub icon: Option<String>,
    #[default]
    pub sort_order: i64,
    pub permission_code: Option<String>,
    #[default]
    pub is_visible: bool,
    #[default]
    pub is_system: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
}

impl Menu {
    pub fn not_deleted() -> laravel::db::Condition {
        Menu::deleted_at.is_null()
    }
}

pub struct MenuPolicy;

#[policy]
impl MenuPolicy {
    pub async fn view_any(user: &User) -> laravel::Result<bool> {
        Ok(user.is_super_admin || user.has_permission("menus.view").await?)
    }

    pub async fn create(user: &User) -> laravel::Result<bool> {
        Ok(user.is_super_admin || user.has_permission("menus.create").await?)
    }

    pub async fn update(user: &User, menu: &Menu) -> laravel::Result<Access> {
        if menu.is_system {
            return Ok(Access::deny("系统内置菜单不可修改。"));
        }

        if user.is_super_admin {
            return Ok(Access::allow());
        }

        if !user.has_permission("menus.update").await? {
            return Ok(Access::deny("没有权限修改菜单。"));
        }

        Ok(Access::allow())
    }

    pub async fn delete(user: &User, menu: &Menu) -> laravel::Result<Access> {
        if menu.is_system {
            return Ok(Access::deny("系统内置菜单不可删除。"));
        }

        if user.is_super_admin {
            return Ok(Access::allow());
        }

        if !user.has_permission("menus.delete").await? {
            return Ok(Access::deny("没有权限删除菜单。"));
        }

        Ok(Access::allow())
    }
}

#[factory(Menu)]
pub struct MenuFactory;

impl MenuFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Menu> {
        create!(Menu {
            parent_id: None::<i64>,
            title: fake.word(),
            code: format!("menu_{}", fake.unique().alphanumeric(10)),
            path: "/admin".to_owned(),
            icon: None::<String>,
            sort_order: 0,
            permission_code: None::<String>,
            is_visible: true,
            is_system: false,
        })
    }
}
