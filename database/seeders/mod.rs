mod enums;
mod rbac;
mod super_admin;

pub use enums::enums;
pub use rbac::rbac;
pub use super_admin::super_admin;

use laravel::db::seeder;
use laravel::model::create;

use crate::models::User;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    rbac().await?;
    enums().await?;
    super_admin().await?;

    if User::first_where(User::email.eq("test@example.com")).await?.is_none() {
        create!(User::factory() {
            name: "测试",
            username: "test",
            email: "test@example.com",
        })
        .await?;
    }

    Ok(())
}
