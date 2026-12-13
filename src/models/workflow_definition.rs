use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct WorkflowDefinition {
    pub id: i64,
    pub name: String,
    pub code: String,
    pub description: Option<String>,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
}

impl WorkflowDefinition {
    pub fn not_deleted() -> laravel::db::Condition {
        WorkflowDefinition::deleted_at.is_null()
    }
}
