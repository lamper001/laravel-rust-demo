use laravel::auth::Auth;
use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::models::User;

#[middleware]
pub async fn require_permission(
    auth: Auth<User>,
    request: Request,
    next: Next,
    code: &'static str,
) -> laravel::Result<Response> {
    let Some(user) = auth.user().await? else {
        laravel::abort!(403, "请先登录。");
    };

    if !user.has_permission(code).await? {
        laravel::abort!(403, "没有权限执行此操作。");
    }

    Ok(next.run(request).await)
}
