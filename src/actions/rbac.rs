use laravel::db;
use laravel::hash::Password;
use laravel::model::{create, joined, update};
use laravel::time::Timestamp;

use crate::models::{AuditLog, Membership, Role, User};

pub async fn assign_roles(user: &User, role_ids: &[i64]) -> laravel::Result<()> {
    let super_admin_role = Role::query()
        .filter(Role::code.eq("super_admin") & Role::not_deleted())
        .first()
        .await?;
    let keeps_super_admin = super_admin_role
        .as_ref()
        .is_some_and(|role| role_ids.contains(&role.id));

    if user.is_super_admin && !keeps_super_admin {
        ensure_last_super_admin(user).await?;
    }

    user.roles().sync(role_ids).await?;

    update!(User::query().filter(User::id.eq(user.id)) {
        is_super_admin: keeps_super_admin,
    })
    .await?;

    Ok(())
}

pub async fn assign_permissions(role: &Role, permission_ids: &[i64]) -> laravel::Result<()> {
    role.permissions().sync(permission_ids).await?;

    Ok(())
}

pub async fn ensure_last_super_admin(user: &User) -> laravel::Result<()> {
    if !user.is_super_admin || !user.is_active {
        return Ok(());
    }

    let active_super_admins = User::query()
        .filter(User::is_super_admin.eq(true) & User::is_active.eq(true) & User::not_deleted())
        .count()
        .await?;

    if active_super_admins <= 1 {
        laravel::abort!(403, "不能禁用、删除或移除最后一个超级管理员。");
    }

    Ok(())
}

pub async fn toggle_status(user: &User, active: bool) -> laravel::Result<()> {
    if !active {
        ensure_last_super_admin(user).await?;
    }

    update!(User::query().filter(User::id.eq(user.id)) {
        is_active: active,
    })
    .await?;

    Ok(())
}

pub async fn reset_password(user: &User, password: &Password) -> laravel::Result<()> {
    let hash = laravel::hash::make(password).await?;

    update!(User::query().filter(User::id.eq(user.id)) {
        password: hash,
    })
    .await?;

    Ok(())
}

pub async fn grant_roles(user: &User, role_ids: &[i64], expires_at: Timestamp) -> laravel::Result<()> {
    for role_id in role_ids {
        let existing = user.roles().joined().find(*role_id).await?;

        match existing {
            Some(membership) => {
                let still_valid = membership
                    .join
                    .expires_at
                    .is_none_or(|expires_at| expires_at > laravel::now().timestamp());

                if still_valid {
                    continue;
                }

                user.roles()
                    .update_join_row(
                        &membership,
                        joined!(Membership {
                            expires_at: Some(expires_at)
                        }),
                    )
                    .await?;
            }
            None => {
                user.roles()
                    .attach((
                        *role_id,
                        joined!(Membership {
                            expires_at: Some(expires_at)
                        }),
                    ))
                    .await?;
            }
        }
    }

    Ok(())
}

pub async fn revoke_expired_roles() -> laravel::Result<usize> {
    let expired: Vec<(i64, i64)> = db::table("role_user")
        .filter(db::col("expires_at").is_not_null() & db::col("expires_at").lt(laravel::now()))
        .select(["user_id", "role_id"])
        .get()
        .await?;

    for (user_id, role_id) in &expired {
        create!(AuditLog {
            user_id: Some(*user_id),
            action: "approvals.revoke_expired",
            target_type: Some("Role".to_owned()),
            target_id: Some(role_id.to_string()),
            description: format!("回收用户 {user_id} 的过期角色授权"),
        })
        .await?;
    }

    let count = db::table("role_user")
        .filter(db::col("expires_at").is_not_null() & db::col("expires_at").lt(laravel::now()))
        .delete()
        .await?;

    Ok(count as usize)
}
