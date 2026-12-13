use laravel::auth::policy;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::User;

#[model]
pub struct LoginLog {
    pub id: i64,
    pub user_id: Option<i64>,
    pub user_name: Option<String>,
    pub email: String,
    pub event: String,
    pub successful: bool,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

pub struct LoginLogPolicy;

#[policy]
impl LoginLogPolicy {
    pub async fn view_any(user: &User) -> laravel::Result<bool> {
        Ok(user.is_super_admin || user.has_permission("login_logs.view").await?)
    }

    pub async fn view(user: &User, _log: &LoginLog) -> laravel::Result<bool> {
        Ok(user.is_super_admin || user.has_permission("login_logs.view").await?)
    }
}

#[factory(LoginLog)]
pub struct LoginLogFactory;

impl LoginLogFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<LoginLog> {
        create!(LoginLog {
            user_id: None::<i64>,
            email: fake.unique().email(),
            event: "login".to_owned(),
            successful: true,
            ip_address: Some("127.0.0.1".to_owned()),
            user_agent: None::<String>,
        })
    }
}
