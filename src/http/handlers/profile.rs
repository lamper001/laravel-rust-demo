use laravel::auth::{Auth, Authenticated};
use laravel::db::{self, col, values};
use laravel::hash::Password;
use laravel::http::{Response, UploadedFile, header};
use laravel::inertia::{self, Page, props};
use laravel::model::{Relation, update};
use laravel::prelude::*;

use crate::models::{Role, User};

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateProfile {
    #[validate(
        required.message("请输入姓名。"),
        max_length(255).message("姓名不能超过 :max 个字符。"),
    )]
    pub name: String,
    #[transform(lowercase)]
    #[validate(
        required.message("请输入邮箱地址。"),
        email.message("请输入有效的邮箱地址。"),
        unique(User::email, ignore = user).message("该邮箱已被注册。"),
    )]
    pub email: String,
    #[transform(lowercase)]
    #[validate(
        required.message("请输入用户名。"),
        max_length(100).message("用户名不能超过 :max 个字符。"),
        ascii.message("用户名只能包含英文字母、数字、下划线和连字符。"),
        alpha_dash.message("用户名只能包含英文字母、数字、下划线和连字符。"),
        unique(User::username, ignore = user).message("该用户名已被使用。"),
    )]
    pub username: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateAvatar {
    #[validate(
        required.message("请选择头像。"),
        image.message("头像必须是图片。"),
        max_kilobytes(2048).message("头像不能超过 2MB。"),
    )]
    pub avatar: UploadedFile,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdatePassword {
    #[validate(
        required.message("请输入当前密码。"),
        current_password.message("当前密码不正确。"),
    )]
    pub current_password: Password,
    #[validate(
        required.message("请输入新密码。"),
        password.message("密码至少需要 8 个字符。"),
        confirmed.message("两次输入的密码不一致。"),
    )]
    pub password: Password,
}

pub async fn show(Authenticated(mut user): Authenticated<User>) -> laravel::Result<Page> {
    user.load(User::roles.query(|roles| roles.filter(Role::not_deleted())))
        .await?;

    Ok(inertia::render("Profile/Edit", props! { user }))
}

pub async fn update(
    Authenticated(mut user): Authenticated<User>,
    Valid(form): Valid<UpdateProfile>,
) -> laravel::Result<Redirect> {
    update!(user {
        name: &form.name,
        email: &form.email,
        username: Some(form.username.as_str()),
    })
    .await?;

    inertia::flash("toast", "个人资料更新成功。")?;

    Ok(Redirect::back())
}

pub async fn update_avatar(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<UpdateAvatar>,
) -> laravel::Result<Redirect> {
    let avatar_type = form.avatar.content_type().map(str::to_owned);
    let bytes = form.avatar.bytes().await?;

    db::table("user_avatars")
        .upsert(
            values! { user_id: user.id, avatar: bytes, avatar_type: avatar_type },
            ["user_id"],
            ["avatar", "avatar_type"],
        )
        .await?;

    inertia::flash("toast", "头像已更新。")?;

    Ok(Redirect::back())
}

pub async fn avatar(Authenticated(user): Authenticated<User>) -> laravel::Result<Response> {
    let avatar: Option<(Option<Vec<u8>>, Option<String>)> = db::table("user_avatars")
        .filter(col("user_id").eq(user.id))
        .select(["avatar", "avatar_type"])
        .first()
        .await?;

    match avatar.and_then(|(bytes, content_type)| bytes.zip(content_type)) {
        Some((bytes, content_type)) => Ok((
            [
                (header::CONTENT_TYPE, content_type.as_str()),
                (header::CACHE_CONTROL, "no-store"),
            ],
            bytes,
        )
            .into_response()),
        None => Ok(laravel::http::StatusCode::NOT_FOUND.into_response()),
    }
}

pub async fn update_password(auth: Auth<User>, Valid(form): Valid<UpdatePassword>) -> laravel::Result<Redirect> {
    auth.update_password(&form.password).await?;

    inertia::flash("toast", "密码修改成功。")?;

    Ok(Redirect::back())
}
