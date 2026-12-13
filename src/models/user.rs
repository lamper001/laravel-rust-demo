use std::collections::{HashMap, HashSet};

use laravel::auth::{Access, Authenticatable, RememberToken, policy};
use laravel::hash::PasswordHash;
use laravel::model::{BelongsToMany, Faker, IntoCreate, create, factory, model, update};
use laravel::time::Timestamp;

use crate::models::{Membership, Permission, Role};

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub username: Option<String>,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    #[default]
    pub is_active: bool,
    #[default]
    pub is_super_admin: bool,
    pub last_login_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,

    #[belongs_to_many(foreign_join_key = "user_id", related_join_key = "role_id")]
    pub roles: BelongsToMany<Role, Membership>,
}

impl User {
    pub fn not_deleted() -> laravel::db::Condition {
        User::deleted_at.is_null()
    }

    pub async fn permission_codes(&self) -> laravel::Result<Vec<String>> {
        let all: Vec<Permission> = Permission::query()
            .filter(Permission::not_deleted())
            .order_by(Permission::id)
            .get()
            .await?;

        let mut granted: HashSet<String> = if self.is_super_admin {
            all.iter().map(|permission| permission.code.clone()).collect()
        } else {
            let roles: Vec<Role> = self
                .roles()
                .query()
                .filter(Role::not_deleted())
                .with(Role::permissions)
                .get()
                .await?;

            roles
                .into_iter()
                .flat_map(|role| (&role.permissions).into_iter().cloned().collect::<Vec<_>>())
                .map(|permission| permission.code)
                .collect()
        };

        // 父级权限包含子级：把直接授予的 code 展开为含所有子孙 code 的集合。
        let mut id_by_code = HashMap::new();
        let mut code_by_id = HashMap::new();
        let mut children_by_parent: HashMap<i64, Vec<i64>> = HashMap::new();

        for permission in &all {
            id_by_code.insert(permission.code.clone(), permission.id);
            code_by_id.insert(permission.id, permission.code.clone());

            if let Some(parent_id) = permission.parent_id {
                children_by_parent.entry(parent_id).or_default().push(permission.id);
            }
        }

        // 只保留未软删除权限的 code（角色预加载可能带出已软删权限）。
        granted.retain(|code| id_by_code.contains_key(code));

        let mut stack: Vec<i64> = granted
            .iter()
            .filter_map(|code| id_by_code.get(code).copied())
            .collect();

        while let Some(id) = stack.pop() {
            let Some(children) = children_by_parent.get(&id) else {
                continue;
            };

            for child_id in children {
                if let Some(code) = code_by_id.get(child_id)
                    && granted.insert(code.clone())
                {
                    stack.push(*child_id);
                }
            }
        }

        let mut codes: Vec<String> = granted.into_iter().collect();
        codes.sort();

        Ok(codes)
    }

    pub async fn has_permission(&self, code: &str) -> laravel::Result<bool> {
        Ok(self.is_super_admin
            || self
                .permission_codes()
                .await?
                .iter()
                .any(|permission| permission == code))
    }
}

pub struct UserPolicy;

#[policy]
impl UserPolicy {
    pub async fn view_any(user: &User) -> laravel::Result<bool> {
        Ok(user.is_super_admin || user.has_permission("users.view").await?)
    }

    pub async fn create(user: &User) -> laravel::Result<bool> {
        Ok(user.is_super_admin || user.has_permission("users.create").await?)
    }

    pub async fn update(user: &User, _target: &User) -> laravel::Result<bool> {
        Ok(user.is_super_admin || user.has_permission("users.update").await?)
    }

    pub async fn delete(user: &User, target: &User) -> laravel::Result<Access> {
        if user.id == target.id {
            return Ok(Access::deny("不能删除自己的账户。"));
        }

        if user.is_super_admin {
            return Ok(Access::allow());
        }

        if !user.has_permission("users.delete").await? {
            return Ok(Access::deny("没有权限删除用户。"));
        }

        Ok(Access::allow())
    }

    pub async fn assign_roles(user: &User, _target: &User) -> laravel::Result<bool> {
        Ok(user.is_super_admin || user.has_permission("users.assign_roles").await?)
    }

    pub async fn toggle_status(user: &User, _target: &User) -> laravel::Result<bool> {
        Ok(user.is_super_admin || user.has_permission("users.toggle_status").await?)
    }

    pub async fn reset_password(user: &User, _target: &User) -> laravel::Result<bool> {
        Ok(user.is_super_admin || user.has_permission("users.reset_password").await?)
    }

    pub async fn kick(user: &User, _target: &User) -> laravel::Result<bool> {
        Ok(user.is_super_admin || user.has_permission("users.kick").await?)
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            email_verified_at: laravel::now(),
            password: "password",
        })
    }

    pub fn unverified(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }

    pub fn disabled(self) -> Self {
        self.state(|user, _| user.is_active(false))
    }

    pub fn admin(self) -> Self {
        self.after_creating(|user| async move {
            let mut user = user;
            let role = match Role::first_where(Role::code.eq("super_admin")).await? {
                Some(role) => role,
                None => {
                    create!(Role {
                        name: "超级管理员",
                        code: "super_admin",
                        description: None::<String>,
                        is_system: true,
                    })
                    .await?
                }
            };

            user.roles().attach(&role).await?;
            update!(user { is_super_admin: true }).await?;

            Ok(())
        })
    }
}
