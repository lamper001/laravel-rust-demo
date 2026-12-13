use laravel::model::join_row;
use laravel::time::Timestamp;

#[join_row(table = "role_user")]
pub struct Membership {
    pub expires_at: Option<Timestamp>,
}
