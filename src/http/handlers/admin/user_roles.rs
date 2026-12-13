use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::actions::{audit, rbac};
use crate::models::{Role, User, UserPolicy};

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateUserRoles {
    #[serde(default)]
    #[validate(each(exists(Role::id, filter = Role::deleted_at.is_null())))]
    pub role_ids: Vec<i64>,
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    user: User,
    form: ValidRequest<UpdateUserRoles>,
) -> laravel::Result<Redirect> {
    actor.authorize(UserPolicy::assign_roles, &user).await?;

    db::transaction(async |_| {
        rbac::assign_roles(&user, &form.role_ids).await?;

        audit::record(
            &actor,
            "users.assign_roles",
            Some("User"),
            Some(user.id.to_string()),
            format!("分配用户 {} 的角色", user.email),
            form.request(),
        )
        .await?;

        Ok(())
    })
    .await?;

    inertia::flash("toast", "用户角色已更新。")?;

    Ok(Redirect::back())
}
