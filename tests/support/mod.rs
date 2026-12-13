#![allow(dead_code)]

use app::models::{Permission, Role, User};
use laravel::model::{create, update};

pub async fn admin() -> laravel::Result<User> {
    User::factory().admin().create().await
}

pub async fn disabled_admin() -> laravel::Result<User> {
    let mut user = admin().await?;

    update!(User::query().filter(User::id.eq(user.id)) {
        is_active: false,
    })
    .await?;
    user.is_active = false;

    Ok(user)
}

pub async fn user_with_permissions(codes: &[&str]) -> laravel::Result<User> {
    let user = User::factory().create().await?;
    let role = create!(Role::factory() {
        name: "测试角色",
        code: format!("test_role_{}", user.id),
    })
    .await?;

    let mut permission_ids = Vec::new();

    for code in codes {
        if let Some(permission) = Permission::first_where(Permission::code.eq(*code)).await? {
            permission_ids.push(permission.id);
        }
    }

    role.permissions().attach(&permission_ids).await?;
    user.roles().attach(&role).await?;

    Ok(user)
}
