use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct WorkflowRecord {
    pub id: i64,
    pub workflow_instance_id: i64,
    pub workflow_node_id: Option<i64>,
    pub operator_id: i64,
    pub action: String,
    pub comment: Option<String>,
    pub created_at: Timestamp,
}
