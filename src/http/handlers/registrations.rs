use laravel::hash::Password;
use laravel::inertia::{self, Page};
use laravel::model::create;
use laravel::prelude::*;

use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct NewRegistration {
    #[validate(
        required.message("请输入姓名。"),
        max_length(255).message("姓名不能超过 :max 个字符。"),
        invalid = "姓名格式不正确。",
    )]
    pub name: String,
    #[transform(lowercase)]
    #[validate(
        required.message("请输入邮箱地址。"),
        email.message("请输入有效的邮箱地址。"),
        unique(User::email).message("该邮箱已被注册。"),
        invalid = "邮箱格式不正确。",
    )]
    pub email: String,
    #[transform(lowercase)]
    #[validate(
        required.message("请输入用户名。"),
        max_length(100).message("用户名不能超过 :max 个字符。"),
        ascii.message("用户名只能包含英文字母、数字、下划线和连字符。"),
        alpha_dash.message("用户名只能包含英文字母、数字、下划线和连字符。"),
        unique(User::username).message("该用户名已被使用。"),
    )]
    pub username: String,
    #[validate(
        required.message("请输入密码。"),
        password.message("密码至少需要 8 个字符。"),
        confirmed.message("两次输入的密码不一致。"),
        invalid = "密码格式不正确。",
    )]
    pub password: Password,
}

pub async fn create() -> Page {
    inertia::render("Auth/Register", ())
}

pub async fn store(Valid(form): Valid<NewRegistration>) -> laravel::Result<Redirect> {
    create!(User {
        name: &form.name,
        email: &form.email,
        username: Some(form.username.as_str()),
        password: &form.password,
        is_active: false,
    })
    .await?;

    Ok(Redirect::to("/login").with("status", "注册成功，请等待管理员启用账号后再登录。"))
}
