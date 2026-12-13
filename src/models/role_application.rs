use laravel::model::model;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::InstanceStatus;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, laravel::Enum)]
#[serde(rename_all = "snake_case")]
pub enum Duration {
    Month1,
    Month3,
    HalfYear,
    Year,
}

impl Duration {
    pub fn days(self) -> i64 {
        match self {
            Duration::Month1 => 30,
            Duration::Month3 => 90,
            Duration::HalfYear => 180,
            Duration::Year => 365,
        }
    }
}

#[model]
pub struct RoleApplication {
    pub id: i64,
    pub applicant_id: i64,
    pub role_ids: serde_json::Value,
    pub duration: Duration,
    pub expires_at: Timestamp,
    pub reason: String,
    pub status: InstanceStatus,
    pub workflow_instance_id: Option<i64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
}

impl RoleApplication {
    pub fn not_deleted() -> laravel::db::Condition {
        RoleApplication::deleted_at.is_null()
    }
}
