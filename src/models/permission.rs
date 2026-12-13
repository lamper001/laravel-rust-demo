use laravel::auth::{Access, policy};
use laravel::model::{BelongsToMany, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Role, User};

#[model]
pub struct Permission {
    pub id: i64,
    pub parent_id: Option<i64>,
    pub name: String,
    pub code: String,
    pub description: Option<String>,
    #[default]
    pub is_system: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,

    #[belongs_to_many(
        table = "permission_role",
        foreign_join_key = "permission_id",
        related_join_key = "role_id"
    )]
    pub roles: BelongsToMany<Role>,
}

impl Permission {
    pub fn not_deleted() -> laravel::db::Condition {
        Permission::deleted_at.is_null()
    }
}

pub struct PermissionPolicy;

#[policy]
impl PermissionPolicy {
    pub async fn view_any(user: &User) -> laravel::Result<bool> {
        Ok(user.is_super_admin || user.has_permission("permissions.view").await?)
    }

    pub async fn create(user: &User) -> laravel::Result<bool> {
        Ok(user.is_super_admin || user.has_permission("permissions.create").await?)
    }

    pub async fn update(user: &User, permission: &Permission) -> laravel::Result<Access> {
        if permission.is_system {
            return Ok(Access::deny("系统内置权限不可修改。"));
        }

        if user.is_super_admin {
            return Ok(Access::allow());
        }

        if !user.has_permission("permissions.update").await? {
            return Ok(Access::deny("没有权限修改权限。"));
        }

        Ok(Access::allow())
    }

    pub async fn delete(user: &User, permission: &Permission) -> laravel::Result<Access> {
        if permission.is_system {
            return Ok(Access::deny("系统内置权限不可删除。"));
        }

        let has_children = Permission::query()
            .filter(Permission::parent_id.eq(permission.id) & Permission::not_deleted())
            .count()
            .await?
            > 0;
        if has_children {
            return Ok(Access::deny("该权限包含子权限，请先删除子权限。"));
        }

        if user.is_super_admin {
            return Ok(Access::allow());
        }

        if !user.has_permission("permissions.delete").await? {
            return Ok(Access::deny("没有权限删除权限。"));
        }

        Ok(Access::allow())
    }
}

#[factory(Permission)]
pub struct PermissionFactory;

impl PermissionFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Permission> {
        create!(Permission {
            parent_id: None::<i64>,
            name: fake.word(),
            code: format!("permission_{}", fake.unique().alphanumeric(10)),
            description: None::<String>,
            is_system: false,
        })
    }
}
