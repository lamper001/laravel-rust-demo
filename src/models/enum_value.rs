use laravel::auth::policy;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{EnumGroup, User};

#[model]
pub struct EnumValue {
    pub id: i64,
    pub group_id: i64,
    pub code: String,
    pub label: String,
    #[default]
    pub sort_order: i64,
    #[default]
    pub is_enabled: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,

    #[belongs_to(foreign_key = "group_id")]
    pub group: BelongsTo<EnumGroup>,
}

impl EnumValue {
    pub fn not_deleted() -> laravel::db::Condition {
        EnumValue::deleted_at.is_null()
    }
}

pub struct EnumValuePolicy;

#[policy]
impl EnumValuePolicy {
    pub async fn create(user: &User) -> laravel::Result<bool> {
        Ok(user.is_super_admin || user.has_permission("enums.update").await?)
    }

    pub async fn update(user: &User, _value: &EnumValue) -> laravel::Result<bool> {
        Ok(user.is_super_admin || user.has_permission("enums.update").await?)
    }

    pub async fn delete(user: &User, _value: &EnumValue) -> laravel::Result<bool> {
        Ok(user.is_super_admin || user.has_permission("enums.update").await?)
    }
}

#[factory(EnumValue)]
pub struct EnumValueFactory;

impl EnumValueFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<EnumValue> {
        create!(EnumValue {
            group_id: 0,
            code: format!("value_{}", fake.unique().alphanumeric(10)),
            label: fake.word(),
            sort_order: 0,
            is_enabled: true,
        })
    }
}
