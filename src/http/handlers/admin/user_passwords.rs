use laravel::auth::Authenticated;
use laravel::db;
use laravel::hash::Password;
use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::actions::{audit, rbac};
use crate::models::{User, UserPolicy};

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateUserPassword {
    #[validate(
        required.message("请输入新密码。"),
        password.message("密码至少需要 8 个字符。"),
        confirmed.message("两次输入的密码不一致。"),
    )]
    pub password: Password,
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    user: User,
    form: ValidRequest<UpdateUserPassword>,
) -> laravel::Result<Redirect> {
    actor.authorize(UserPolicy::reset_password, &user).await?;

    db::transaction(async |_| {
        rbac::reset_password(&user, &form.password).await?;

        audit::record(
            &actor,
            "users.reset_password",
            Some("User"),
            Some(user.id.to_string()),
            format!("重置用户 {} 的密码", user.email),
            form.request(),
        )
        .await?;

        Ok(())
    })
    .await?;

    inertia::flash("toast", "密码重置成功。")?;

    Ok(Redirect::back())
}
