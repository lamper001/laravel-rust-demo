use laravel::model::model;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, laravel::Enum)]
#[serde(rename_all = "snake_case")]
pub enum NodeApproverType {
    SuperAdmin,
    Permission,
    Role,
    User,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, laravel::Enum)]
#[serde(rename_all = "snake_case")]
pub enum SignType {
    Any,
    All,
    Sequential,
}

#[model]
pub struct WorkflowNode {
    pub id: i64,
    pub workflow_definition_id: i64,
    pub name: String,
    #[default]
    pub sort_order: i64,
    pub approver_type: NodeApproverType,
    pub approver_value: Option<String>,
    #[default]
    pub sign_type: SignType,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
