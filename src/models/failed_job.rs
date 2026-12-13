use laravel::auth::policy;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::User;

#[model]
pub struct FailedJob {
    pub id: i64,
    pub job_id: String,
    pub connection: String,
    pub queue: String,
    pub payload: String,
    pub error: String,
    pub failed_at: Timestamp,
}

pub struct FailedJobPolicy;

#[policy]
impl FailedJobPolicy {
    pub async fn view_any(user: &User) -> laravel::Result<bool> {
        Ok(user.is_super_admin || user.has_permission("jobs.view").await?)
    }

    pub async fn view(user: &User, _job: &FailedJob) -> laravel::Result<bool> {
        Ok(user.is_super_admin || user.has_permission("jobs.view").await?)
    }

    pub async fn delete(user: &User, _job: &FailedJob) -> laravel::Result<bool> {
        Ok(user.is_super_admin || user.has_permission("jobs.delete").await?)
    }
}

#[factory(FailedJob)]
pub struct FailedJobFactory;

impl FailedJobFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<FailedJob> {
        create!(FailedJob {
            job_id: "job-0".to_owned(),
            connection: "database".to_owned(),
            queue: "default".to_owned(),
            payload: "{}".to_owned(),
            error: "failed".to_owned(),
            failed_at: laravel::now(),
        })
    }
}
