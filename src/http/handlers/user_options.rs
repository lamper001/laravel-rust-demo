use serde::Serialize;

use crate::models::User;

#[derive(Serialize)]
pub struct UserOption {
    pub id: i64,
    pub name: String,
    pub username: Option<String>,
}

pub async fn available_users() -> laravel::Result<Vec<UserOption>> {
    let users = User::query()
        .filter(User::is_active.eq(true) & User::not_deleted())
        .order_by(User::id)
        .get()
        .await?;

    Ok(users
        .into_iter()
        .map(|user| UserOption {
            id: user.id,
            name: user.name,
            username: user.username,
        })
        .collect())
}
