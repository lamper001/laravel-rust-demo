use laravel::auth::{Access, policy};
use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{EnumValue, User};

#[model]
pub struct EnumGroup {
    pub id: i64,
    pub code: String,
    pub name: String,
    #[default]
    pub is_system: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,

    #[has_many(foreign_key = "group_id")]
    pub values: HasMany<EnumValue>,
}

impl EnumGroup {
    pub fn not_deleted() -> laravel::db::Condition {
        EnumGroup::deleted_at.is_null()
    }
}

pub struct EnumGroupPolicy;

#[policy]
impl EnumGroupPolicy {
    pub async fn view_any(user: &User) -> laravel::Result<bool> {
        Ok(user.is_super_admin || user.has_permission("enums.view").await?)
    }

    pub async fn create(user: &User) -> laravel::Result<bool> {
        Ok(user.is_super_admin || user.has_permission("enums.create").await?)
    }

    pub async fn update(user: &User, _group: &EnumGroup) -> laravel::Result<bool> {
        Ok(user.is_super_admin || user.has_permission("enums.update").await?)
    }

    pub async fn delete(user: &User, group: &EnumGroup) -> laravel::Result<Access> {
        if group.is_system {
            return Ok(Access::deny("系统内置枚举不可删除。"));
        }

        if user.is_super_admin {
            return Ok(Access::allow());
        }

        if !user.has_permission("enums.delete").await? {
            return Ok(Access::deny("没有权限删除枚举。"));
        }

        Ok(Access::allow())
    }
}

#[factory(EnumGroup)]
pub struct EnumGroupFactory;

impl EnumGroupFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<EnumGroup> {
        create!(EnumGroup {
            code: format!("group_{}", fake.unique().alphanumeric(10)),
            name: fake.word(),
            is_system: false,
        })
    }
}
