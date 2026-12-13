use laravel::db::seeder;
use laravel::model::create;
use laravel::prelude::*;

use crate::config::admin::Admin;
use crate::models::{Role, User};

#[seeder]
pub async fn super_admin() -> laravel::Result<()> {
    let config = laravel::config();
    let admin = config.section::<Admin>();
    let (Some(email), Some(password)) = (admin.email.as_deref(), admin.password.as_deref()) else {
        tracing::warn!("未配置 ADMIN_EMAIL / ADMIN_PASSWORD,跳过超级管理员种子账号。");
        return Ok(());
    };

    let email = email.trim().to_lowercase();

    if User::first_where(User::email.eq(&email)).await?.is_some() {
        return Ok(());
    }

    let user = create!(User {
        name: admin.name.as_deref().unwrap_or("超级管理员"),
        username: "admin",
        email: email.as_str(),
        password,
        is_super_admin: true,
    })
    .await?;

    let role = Role::first_where(Role::code.eq("super_admin")).await?.or_abort(500)?;

    user.roles().attach(&role).await?;

    Ok(())
}
