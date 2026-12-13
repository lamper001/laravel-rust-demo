use laravel::auth::policy;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::User;

#[model]
pub struct AuditLog {
    pub id: i64,
    pub user_id: Option<i64>,
    pub user_name: Option<String>,
    pub action: String,
    pub method: Option<String>,
    pub path: Option<String>,
    pub params: Option<String>,
    pub request_id: Option<String>,
    pub target_type: Option<String>,
    pub target_id: Option<String>,
    pub description: String,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

pub struct AuditLogPolicy;

#[policy]
impl AuditLogPolicy {
    pub async fn view_any(user: &User) -> laravel::Result<bool> {
        Ok(user.is_super_admin || user.has_permission("audit_logs.view").await?)
    }

    pub async fn view(user: &User, _log: &AuditLog) -> laravel::Result<bool> {
        Ok(user.is_super_admin || user.has_permission("audit_logs.view").await?)
    }
}

#[factory(AuditLog)]
pub struct AuditLogFactory;

impl AuditLogFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<AuditLog> {
        create!(AuditLog {
            user_id: None::<i64>,
            action: "test.action".to_owned(),
            target_type: None::<String>,
            target_id: None::<String>,
            description: "测试操作日志".to_owned(),
            ip_address: Some("127.0.0.1".to_owned()),
            user_agent: None::<String>,
        })
    }
}
