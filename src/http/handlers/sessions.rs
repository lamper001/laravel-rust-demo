use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page};
use laravel::model::update;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{ValidRequest, invalid};

use crate::actions::login_log;
use crate::http::handlers::dashboard;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct NewSession {
    #[transform(lowercase)]
    #[validate(
        required.message("请输入邮箱或用户名。"),
        max_length(255).message("账号不能超过 :max 个字符。"),
    )]
    pub login: String,
    #[validate(
        required.message("请输入密码。"),
        invalid = "密码格式不正确。",
    )]
    pub password: Password,
    #[serde(default)]
    pub remember: bool,
}

#[laravel::auth::page(login)]
pub async fn create() -> Page {
    inertia::render("Auth/Login", ())
}

pub async fn store(auth: Auth<User>, form: ValidRequest<NewSession>) -> laravel::Result<Redirect> {
    let request = form.request();
    let limit = Limit::per_minute(5);
    let key = format!("login:{}|{}", form.login.to_lowercase(), request.ip());

    rate_limit::check(&key, limit).await??;

    let Some(user) = find_user_by_login(&form.login).await? else {
        rate_limit::hit(&key, limit).await?;
        login_log::record(&form.login, None, None, "failed", false, request).await?;
        invalid!(login => "账号或密码错误。");
    };

    let Some(user) = auth.validate(&user.email, &form.password).await? else {
        rate_limit::hit(&key, limit).await?;
        login_log::record(
            &form.login,
            Some(user.id),
            Some(user.name.as_str()),
            "failed",
            false,
            request,
        )
        .await?;
        invalid!(login => "账号或密码错误。");
    };

    if !user.is_active {
        rate_limit::hit(&key, limit).await?;
        login_log::record(
            &form.login,
            Some(user.id),
            Some(user.name.as_str()),
            "failed",
            false,
            request,
        )
        .await?;
        invalid!(login => "账号已被禁用,请联系管理员。");
    }

    auth.login(&user).remember(form.remember).await?;

    update!(User::query().filter(User::id.eq(user.id)) {
        last_login_at: Some(laravel::now()),
    })
    .await?;

    login_log::record(
        &form.login,
        Some(user.id),
        Some(user.name.as_str()),
        "login",
        true,
        request,
    )
    .await?;
    rate_limit::clear(&key).await?;

    Ok(Redirect::intended(dashboard::show, ()))
}

async fn find_user_by_login(login: &str) -> laravel::Result<Option<User>> {
    if login.contains('@') {
        User::first_where(User::email.eq(login) & User::not_deleted()).await
    } else {
        User::first_where(User::username.eq(login) & User::not_deleted()).await
    }
}

pub async fn destroy(auth: Auth<User>, inertia: Inertia, request: Request) -> laravel::Result<Redirect> {
    if let Some(user) = auth.user().await? {
        login_log::record(
            &user.email,
            Some(user.id),
            Some(user.name.as_str()),
            "logout",
            true,
            &request,
        )
        .await?;
    }

    auth.logout().await?;
    inertia.clear_history();

    Ok(Redirect::to("/"))
}
