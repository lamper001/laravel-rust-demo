use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia;
use laravel::prelude::*;

use crate::actions::{audit, sessions};
use crate::models::{User, UserPolicy};

pub async fn destroy(
    Authenticated(actor): Authenticated<User>,
    user: User,
    request: Request,
) -> laravel::Result<Redirect> {
    actor.authorize(UserPolicy::kick, &user).await?;

    db::transaction(async move |_| {
        sessions::kick(user.id).await?;

        audit::record(
            &actor,
            "users.kick",
            Some("User"),
            Some(user.id.to_string()),
            format!("踢下线用户 {}", user.email),
            &request,
        )
        .await?;

        Ok(())
    })
    .await?;

    inertia::flash("toast", "该用户已被踢下线。")?;

    Ok(Redirect::back())
}
