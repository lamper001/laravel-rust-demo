use laravel::auth::policy;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::User;

#[model]
pub struct Job {
    pub id: i64,
    pub queue: String,
    pub payload: String,
    #[default]
    pub attempts: i32,
    pub reserved_at: Option<Timestamp>,
    pub available_at: Timestamp,
    pub created_at: Timestamp,
}

pub struct JobPolicy;

#[policy]
impl JobPolicy {
    pub async fn view_any(user: &User) -> laravel::Result<bool> {
        Ok(user.is_super_admin || user.has_permission("jobs.view").await?)
    }

    pub async fn view(user: &User, _job: &Job) -> laravel::Result<bool> {
        Ok(user.is_super_admin || user.has_permission("jobs.view").await?)
    }

    pub async fn delete(user: &User, _job: &Job) -> laravel::Result<bool> {
        Ok(user.is_super_admin || user.has_permission("jobs.delete").await?)
    }
}

#[factory(Job)]
pub struct JobFactory;

impl JobFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<Job> {
        create!(Job {
            queue: "default".to_owned(),
            payload: "{}".to_owned(),
            attempts: 0,
            reserved_at: None::<Timestamp>,
            available_at: laravel::now(),
        })
    }
}
