use laravel::auth::Authenticated;
use laravel::db;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::{Relation, create, update};
use laravel::prelude::*;
use laravel::validation::ValidRequest;
use serde::Serialize;

use crate::actions::{audit, dict, rbac, sessions};
use crate::models::{Role, User, UserPolicy};

#[laravel::query]
#[derive(Serialize)]
pub struct Filters {
    #[validate(max_length(100))]
    pub search: Option<String>,
    #[validate(one_of("name", "email", "username", "id"))]
    pub sort: Option<String>,
    #[validate(one_of("asc", "desc"))]
    pub direction: Option<String>,
    #[validate(one_of("active", "disabled"))]
    pub status: Option<String>,
    #[default = 1]
    #[validate(min_value(1))]
    pub page: u32,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreUser {
    #[validate(
        required.message("请输入姓名。"),
        max_length(255).message("姓名不能超过 :max 个字符。"),
    )]
    pub name: String,
    #[transform(lowercase)]
    #[validate(
        required.message("请输入邮箱地址。"),
        email.message("请输入有效的邮箱地址。"),
        unique(User::email).message("该邮箱已被注册。"),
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
    )]
    pub password: Password,
    #[serde(default)]
    #[validate(each(exists(Role::id, filter = Role::deleted_at.is_null())))]
    pub role_ids: Vec<i64>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateUser {
    #[validate(
        required.message("请输入姓名。"),
        max_length(255).message("姓名不能超过 :max 个字符。"),
    )]
    pub name: String,
    #[transform(lowercase)]
    #[validate(
        required.message("请输入邮箱地址。"),
        email.message("请输入有效的邮箱地址。"),
        unique(User::email, ignore = route("user")).message("该邮箱已被注册。"),
    )]
    pub email: String,
    #[transform(lowercase)]
    #[validate(
        required.message("请输入用户名。"),
        max_length(100).message("用户名不能超过 :max 个字符。"),
        ascii.message("用户名只能包含英文字母、数字、下划线和连字符。"),
        alpha_dash.message("用户名只能包含英文字母、数字、下划线和连字符。"),
        unique(User::username, ignore = route("user")).message("该用户名已被使用。"),
    )]
    pub username: String,
    #[serde(default)]
    pub is_active: bool,
    #[serde(default)]
    #[validate(each(exists(Role::id, filter = Role::deleted_at.is_null())))]
    pub role_ids: Vec<i64>,
}

pub async fn index(Authenticated(actor): Authenticated<User>, Query(filters): Query<Filters>) -> laravel::Result<Page> {
    actor.authorize(UserPolicy::view_any, ()).await?;

    let search = filters
        .search
        .as_ref()
        .map(|term| User::name.contains(term) | User::email.contains(term) | User::username.contains(term));
    let status = filters
        .status
        .as_ref()
        .map(|status| User::is_active.eq(status.as_str() == "active"));
    let query = User::query().filter(User::not_deleted()).filter(search).filter(status);
    let sort = filters.sort.as_deref().unwrap_or("id");
    let direction = filters.direction.as_deref().unwrap_or("desc");

    let query = match (sort, direction) {
        ("name", "asc") => query.order_by(User::name).order_by(User::id),
        ("name", _) => query.order_by(User::name.desc()).order_by(User::id.desc()),
        ("email", "asc") => query.order_by(User::email).order_by(User::id),
        ("email", _) => query.order_by(User::email.desc()).order_by(User::id.desc()),
        ("username", "asc") => query.order_by(User::username).order_by(User::id),
        ("username", _) => query.order_by(User::username.desc()).order_by(User::id.desc()),
        ("id", "asc") => query.order_by(User::id),
        _ => query.order_by(User::id.desc()),
    };

    let users = query.with(User::roles).paginate(15).await?.appends(&filters);
    let status_options = dict::options(dict::USER_STATUS).await?;
    let online_user_ids: Vec<i64> = sessions::online_user_ids().await?.into_iter().collect();

    Ok(inertia::render(
        "Admin/Users/Index",
        props! { users, filters, statusOptions => status_options, onlineUserIds => online_user_ids },
    ))
}

pub async fn create(Authenticated(actor): Authenticated<User>) -> laravel::Result<Page> {
    actor.authorize(UserPolicy::create, ()).await?;

    let roles: Vec<Role> = Role::query()
        .filter(Role::not_deleted())
        .order_by(Role::name)
        .get()
        .await?;

    Ok(inertia::render("Admin/Users/Create", props! { roles }))
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    form: ValidRequest<StoreUser>,
) -> laravel::Result<Redirect> {
    actor.authorize(UserPolicy::create, ()).await?;

    db::transaction(async |_| {
        let user = create!(User {
            name: &form.name,
            email: &form.email,
            username: Some(form.username.as_str()),
            password: &form.password,
        })
        .await?;

        rbac::assign_roles(&user, &form.role_ids).await?;

        audit::record(
            &actor,
            "users.create",
            Some("User"),
            Some(user.id.to_string()),
            format!("创建用户 {}", user.email),
            form.request(),
        )
        .await?;

        Ok(())
    })
    .await?;

    inertia::flash("toast", "用户创建成功。")?;

    Ok(Redirect::to("/admin/users"))
}

pub async fn show(Authenticated(actor): Authenticated<User>, mut user: User) -> laravel::Result<Page> {
    actor.authorize(UserPolicy::view_any, ()).await?;
    user.load(User::roles.query(|roles| roles.filter(Role::not_deleted())))
        .await?;

    let status_options = dict::options(dict::USER_STATUS).await?;

    Ok(inertia::render(
        "Admin/Users/Show",
        props! { user, statusOptions => status_options },
    ))
}

pub async fn edit(Authenticated(actor): Authenticated<User>, mut user: User) -> laravel::Result<Page> {
    actor.authorize(UserPolicy::update, &user).await?;
    user.load(User::roles.query(|roles| roles.filter(Role::not_deleted())))
        .await?;

    let roles: Vec<Role> = Role::query()
        .filter(Role::not_deleted())
        .order_by(Role::name)
        .get()
        .await?;

    Ok(inertia::render("Admin/Users/Edit", props! { user, roles }))
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    mut user: User,
    form: ValidRequest<UpdateUser>,
) -> laravel::Result<Redirect> {
    actor.authorize(UserPolicy::update, &user).await?;

    db::transaction(async |_| {
        update!(user {
            name: &form.name,
            email: &form.email,
            username: Some(form.username.as_str()),
            is_active: form.is_active,
        })
        .await?;

        rbac::assign_roles(&user, &form.role_ids).await?;

        audit::record(
            &actor,
            "users.update",
            Some("User"),
            Some(user.id.to_string()),
            format!("编辑用户 {}", user.email),
            form.request(),
        )
        .await?;

        Ok(())
    })
    .await?;

    inertia::flash("toast", "用户更新成功。")?;

    Ok(Redirect::back())
}

pub async fn destroy(
    Authenticated(actor): Authenticated<User>,
    mut user: User,
    request: Request,
) -> laravel::Result<Redirect> {
    actor.authorize(UserPolicy::delete, &user).await?;
    rbac::ensure_last_super_admin(&user).await?;

    db::transaction(async move |_| {
        let description = format!("删除用户 {}", user.email);
        let user_id = user.id.to_string();
        update!(user {
            deleted_at: Some(laravel::now())
        })
        .await?;

        audit::record(
            &actor,
            "users.delete",
            Some("User"),
            Some(user_id),
            description,
            &request,
        )
        .await?;

        Ok(())
    })
    .await?;

    inertia::flash("toast", "用户删除成功。")?;

    Ok(Redirect::to("/admin/users"))
}
