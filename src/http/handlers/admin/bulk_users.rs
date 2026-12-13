use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia;
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::actions::{audit, rbac};
use crate::models::{User, UserPolicy};

#[laravel::input]
#[validate(authenticated)]
pub struct BulkUsers {
    #[validate(min_items(1), each(exists(User::id, filter = User::deleted_at.is_null())))]
    pub ids: Vec<i64>,
    #[validate(one_of("enable", "disable", "delete"))]
    pub action: String,
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    form: ValidRequest<BulkUsers>,
) -> laravel::Result<Redirect> {
    db::transaction(async |_| {
        for id in &form.ids {
            let Some(mut user) = User::find(*id).await? else {
                continue;
            };

            match form.action.as_str() {
                "delete" => {
                    actor.authorize(UserPolicy::delete, &user).await?;
                    rbac::ensure_last_super_admin(&user).await?;
                    update!(user {
                        deleted_at: Some(laravel::now())
                    })
                    .await?;
                }
                "enable" => {
                    actor.authorize(UserPolicy::toggle_status, &user).await?;
                    rbac::toggle_status(&user, true).await?;
                }
                "disable" => {
                    actor.authorize(UserPolicy::toggle_status, &user).await?;
                    rbac::toggle_status(&user, false).await?;
                }
                _ => unreachable!("validated action"),
            }
        }

        audit::record(
            &actor,
            "users.bulk",
            Some("User"),
            None,
            format!("批量{} {} 名用户", action_label(&form.action), form.ids.len()),
            form.request(),
        )
        .await?;

        Ok(())
    })
    .await?;

    inertia::flash("toast", "批量操作已完成。")?;

    Ok(Redirect::back())
}

fn action_label(action: &str) -> &'static str {
    match action {
        "delete" => "删除",
        "enable" => "启用",
        _ => "禁用",
    }
}
