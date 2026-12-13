use laravel::auth::{Access, policy};
use laravel::model::{BelongsToMany, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Membership, Permission, User};

#[model]
pub struct Role {
    pub id: i64,
    pub name: String,
    pub code: String,
    pub description: Option<String>,
    #[default]
    pub is_system: bool,
    pub approval_workflow_id: Option<i64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,

    #[belongs_to_many(foreign_join_key = "role_id", related_join_key = "user_id")]
    pub users: BelongsToMany<User, Membership>,
    #[belongs_to_many(
        table = "permission_role",
        foreign_join_key = "role_id",
        related_join_key = "permission_id"
    )]
    pub permissions: BelongsToMany<Permission>,
}

impl Role {
    pub fn not_deleted() -> laravel::db::Condition {
        Role::deleted_at.is_null()
    }
}

pub struct RolePolicy;

#[policy]
impl RolePolicy {
    pub async fn view_any(user: &User) -> laravel::Result<bool> {
        Ok(user.is_super_admin || user.has_permission("roles.view").await?)
    }

    pub async fn create(user: &User) -> laravel::Result<bool> {
        Ok(user.is_super_admin || user.has_permission("roles.create").await?)
    }

    pub async fn update(user: &User, role: &Role) -> laravel::Result<Access> {
        if role.is_system {
            return Ok(Access::deny("系统内置角色不可修改。"));
        }

        if user.is_super_admin {
            return Ok(Access::allow());
        }

        if !user.has_permission("roles.update").await? {
            return Ok(Access::deny("没有权限修改角色。"));
        }

        Ok(Access::allow())
    }

    pub async fn delete(user: &User, role: &Role) -> laravel::Result<Access> {
        if role.is_system {
            return Ok(Access::deny("系统内置角色不可删除。"));
        }

        if user.is_super_admin {
            return Ok(Access::allow());
        }

        if !user.has_permission("roles.delete").await? {
            return Ok(Access::deny("没有权限删除角色。"));
        }

        Ok(Access::allow())
    }

    pub async fn assign_permissions(user: &User, role: &Role) -> laravel::Result<Access> {
        if role.is_system {
            return Ok(Access::deny("系统内置角色的权限不可修改。"));
        }

        if user.is_super_admin {
            return Ok(Access::allow());
        }

        if !user.has_permission("roles.assign_permissions").await? {
            return Ok(Access::deny("没有权限分配角色权限。"));
        }

        Ok(Access::allow())
    }
}

#[factory(Role)]
pub struct RoleFactory;

impl RoleFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Role> {
        create!(Role {
            name: fake.word(),
            code: format!("role_{}", fake.unique().alphanumeric(10)),
            description: None::<String>,
            is_system: false,
        })
    }
}
