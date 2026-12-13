use laravel::model::model;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, laravel::Enum)]
#[serde(rename_all = "snake_case")]
pub enum TaskStatus {
    Pending,
    Approved,
    Rejected,
    Cancelled,
    Transferred,
}

#[model]
pub struct WorkflowTask {
    pub id: i64,
    pub workflow_instance_id: i64,
    pub workflow_node_id: i64,
    pub assignee_id: i64,
    pub status: TaskStatus,
    pub action: Option<String>,
    pub comment: Option<String>,
    pub acted_at: Option<Timestamp>,
    #[default]
    pub is_added: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
