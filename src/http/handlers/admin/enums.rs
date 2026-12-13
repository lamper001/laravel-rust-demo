use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::{Relation, create, update};
use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::actions::audit;
use crate::models::{EnumGroup, EnumGroupPolicy, EnumValue, User};

#[laravel::input]
#[validate(authenticated)]
pub struct StoreEnumGroup {
    #[transform(lowercase)]
    #[validate(
        required.message("请输入枚举标识。"),
        max_length(100).message("枚举标识不能超过 :max 个字符。"),
        ascii.message("枚举标识只能包含英文字母、数字、下划线和连字符。"),
        alpha_dash.message("枚举标识只能包含英文字母、数字、下划线和连字符。"),
        unique(EnumGroup::code).message("该枚举标识已存在。"),
    )]
    pub code: String,
    #[validate(
        required.message("请输入枚举名称。"),
        max_length(255).message("枚举名称不能超过 :max 个字符。"),
    )]
    pub name: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateEnumGroup {
    #[transform(lowercase)]
    #[validate(
        required.message("请输入枚举标识。"),
        max_length(100).message("枚举标识不能超过 :max 个字符。"),
        ascii.message("枚举标识只能包含英文字母、数字、下划线和连字符。"),
        alpha_dash.message("枚举标识只能包含英文字母、数字、下划线和连字符。"),
        unique(EnumGroup::code, ignore = route("enum_group")).message("该枚举标识已存在。"),
    )]
    pub code: String,
    #[validate(
        required.message("请输入枚举名称。"),
        max_length(255).message("枚举名称不能超过 :max 个字符。"),
    )]
    pub name: String,
}

pub async fn index(Authenticated(actor): Authenticated<User>) -> laravel::Result<Page> {
    actor.authorize(EnumGroupPolicy::view_any, ()).await?;

    let groups: Vec<EnumGroup> = EnumGroup::query()
        .filter(EnumGroup::not_deleted())
        .with(EnumGroup::values.query(|values| values.filter(EnumValue::not_deleted())))
        .order_by(EnumGroup::id)
        .get()
        .await?;

    Ok(inertia::render("Admin/Enums/Index", props! { groups }))
}

pub async fn create(Authenticated(actor): Authenticated<User>) -> laravel::Result<Page> {
    actor.authorize(EnumGroupPolicy::create, ()).await?;

    Ok(inertia::render("Admin/Enums/Create", ()))
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    form: ValidRequest<StoreEnumGroup>,
) -> laravel::Result<Redirect> {
    actor.authorize(EnumGroupPolicy::create, ()).await?;

    db::transaction(async |_| {
        let group = create!(EnumGroup {
            code: &form.code,
            name: &form.name,
            is_system: false,
        })
        .await?;

        audit::record(
            &actor,
            "enums.create",
            Some("EnumGroup"),
            Some(group.id.to_string()),
            format!("创建枚举分组 {}", group.name),
            form.request(),
        )
        .await?;

        Ok(())
    })
    .await?;

    inertia::flash("toast", "枚举分组创建成功。")?;

    Ok(Redirect::to("/admin/enums"))
}

pub async fn edit(Authenticated(actor): Authenticated<User>, mut enum_group: EnumGroup) -> laravel::Result<Page> {
    actor.authorize(EnumGroupPolicy::update, &enum_group).await?;
    enum_group
        .load(EnumGroup::values.query(|values| values.filter(EnumValue::not_deleted())))
        .await?;

    Ok(inertia::render("Admin/Enums/Edit", props! { group => enum_group }))
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    mut enum_group: EnumGroup,
    form: ValidRequest<UpdateEnumGroup>,
) -> laravel::Result<Redirect> {
    actor.authorize(EnumGroupPolicy::update, &enum_group).await?;

    // 系统内置分组不允许修改标识。
    let code = if enum_group.is_system {
        enum_group.code.clone()
    } else {
        form.code.clone()
    };

    db::transaction(async |_| {
        update!(enum_group {
            name: &form.name,
            code: &code,
        })
        .await?;

        audit::record(
            &actor,
            "enums.update",
            Some("EnumGroup"),
            Some(enum_group.id.to_string()),
            format!("编辑枚举分组 {}", enum_group.name),
            form.request(),
        )
        .await?;

        Ok(())
    })
    .await?;

    inertia::flash("toast", "枚举分组更新成功。")?;

    Ok(Redirect::back())
}

pub async fn destroy(
    Authenticated(actor): Authenticated<User>,
    mut enum_group: EnumGroup,
    request: Request,
) -> laravel::Result<Redirect> {
    actor.authorize(EnumGroupPolicy::delete, &enum_group).await?;

    db::transaction(async move |_| {
        let description = format!("删除枚举分组 {}", enum_group.name);
        let group_id = enum_group.id.to_string();
        update!(enum_group {
            deleted_at: Some(laravel::now())
        })
        .await?;

        audit::record(
            &actor,
            "enums.delete",
            Some("EnumGroup"),
            Some(group_id),
            description,
            &request,
        )
        .await?;

        Ok(())
    })
    .await?;

    inertia::flash("toast", "枚举分组删除成功。")?;

    Ok(Redirect::to("/admin/enums"))
}
