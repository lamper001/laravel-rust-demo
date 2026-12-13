use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::actions::{audit, rbac};
use crate::models::{User, UserPolicy};

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateUserStatus {
    #[validate(required.message("请指定用户状态。"))]
    pub active: bool,
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    user: User,
    form: ValidRequest<UpdateUserStatus>,
) -> laravel::Result<Redirect> {
    actor.authorize(UserPolicy::toggle_status, &user).await?;

    db::transaction(async |_| {
        rbac::toggle_status(&user, form.active).await?;

        audit::record(
            &actor,
            "users.toggle_status",
            Some("User"),
            Some(user.id.to_string()),
            format!("{}用户 {}", if form.active { "启用" } else { "禁用" }, user.email),
            form.request(),
        )
        .await?;

        Ok(())
    })
    .await?;

    inertia::flash(
        "toast",
        if form.active {
            "用户已启用。"
        } else {
            "用户已禁用。"
        },
    )?;

    Ok(Redirect::back())
}
