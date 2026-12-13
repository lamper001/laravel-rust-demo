use laravel::model::model;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, laravel::Enum)]
#[serde(rename_all = "snake_case")]
pub enum InstanceStatus {
    Pending,
    Approved,
    Rejected,
    Withdrawn,
}

#[model]
pub struct WorkflowInstance {
    pub id: i64,
    pub workflow_definition_id: i64,
    pub subject_type: String,
    pub subject_id: i64,
    pub title: String,
    pub status: InstanceStatus,
    pub current_node_id: Option<i64>,
    pub initiator_id: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
}
