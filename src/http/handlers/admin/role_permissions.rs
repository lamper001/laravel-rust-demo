use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::actions::{audit, rbac};
use crate::models::{Permission, Role, RolePolicy, User};

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateRolePermissions {
    #[serde(default)]
    #[validate(each(exists(Permission::id, filter = Permission::deleted_at.is_null())))]
    pub permission_ids: Vec<i64>,
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    role: Role,
    form: ValidRequest<UpdateRolePermissions>,
) -> laravel::Result<Redirect> {
    actor.authorize(RolePolicy::assign_permissions, &role).await?;

    db::transaction(async |_| {
        rbac::assign_permissions(&role, &form.permission_ids).await?;

        audit::record(
            &actor,
            "roles.assign_permissions",
            Some("Role"),
            Some(role.id.to_string()),
            format!("分配角色 {} 的权限", role.name),
            form.request(),
        )
        .await?;

        Ok(())
    })
    .await?;

    inertia::flash("toast", "角色权限已更新。")?;

    Ok(Redirect::back())
}
