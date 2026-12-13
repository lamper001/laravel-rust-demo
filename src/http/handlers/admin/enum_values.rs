use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};

use crate::actions::audit;
use crate::models::{EnumGroup, EnumValue, EnumValuePolicy, User};

#[laravel::input]
#[validate(authenticated)]
pub struct StoreEnumValue {
    #[transform(lowercase)]
    #[validate(
        required.message("请输入枚举值标识。"),
        max_length(100).message("枚举值标识不能超过 :max 个字符。"),
        ascii.message("枚举值标识只能包含英文字母、数字、下划线和连字符。"),
        alpha_dash.message("枚举值标识只能包含英文字母、数字、下划线和连字符。"),
    )]
    pub code: String,
    #[validate(
        required.message("请输入枚举值名称。"),
        max_length(255).message("枚举值名称不能超过 :max 个字符。"),
    )]
    pub label: String,
    #[validate(min_value(0))]
    pub sort_order: i64,
    #[serde(default)]
    pub is_enabled: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateEnumValue {
    #[transform(lowercase)]
    #[validate(
        required.message("请输入枚举值标识。"),
        max_length(100).message("枚举值标识不能超过 :max 个字符。"),
        ascii.message("枚举值标识只能包含英文字母、数字、下划线和连字符。"),
        alpha_dash.message("枚举值标识只能包含英文字母、数字、下划线和连字符。"),
    )]
    pub code: String,
    #[validate(
        required.message("请输入枚举值名称。"),
        max_length(255).message("枚举值名称不能超过 :max 个字符。"),
    )]
    pub label: String,
    #[validate(min_value(0))]
    pub sort_order: i64,
    #[serde(default)]
    pub is_enabled: bool,
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    enum_group: EnumGroup,
    form: ValidRequest<StoreEnumValue>,
) -> laravel::Result<Redirect> {
    actor.authorize(EnumValuePolicy::create, ()).await?;

    ensure_unique_code(enum_group.id, None, &form.code).await?;

    db::transaction(async |_| {
        let value = create!(EnumValue {
            group_id: enum_group.id,
            code: &form.code,
            label: &form.label,
            sort_order: form.sort_order,
            is_enabled: form.is_enabled,
        })
        .await?;

        audit::record(
            &actor,
            "enums.value.create",
            Some("EnumValue"),
            Some(value.id.to_string()),
            format!("创建枚举值 {}", value.label),
            form.request(),
        )
        .await?;

        Ok(())
    })
    .await?;

    inertia::flash("toast", "枚举值创建成功。")?;

    Ok(Redirect::back())
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    mut enum_value: EnumValue,
    form: ValidRequest<UpdateEnumValue>,
) -> laravel::Result<Redirect> {
    actor.authorize(EnumValuePolicy::update, &enum_value).await?;

    ensure_unique_code(enum_value.group_id, Some(enum_value.id), &form.code).await?;

    db::transaction(async |_| {
        update!(enum_value {
            code: &form.code,
            label: &form.label,
            sort_order: form.sort_order,
            is_enabled: form.is_enabled,
        })
        .await?;

        audit::record(
            &actor,
            "enums.value.update",
            Some("EnumValue"),
            Some(enum_value.id.to_string()),
            format!("编辑枚举值 {}", enum_value.label),
            form.request(),
        )
        .await?;

        Ok(())
    })
    .await?;

    inertia::flash("toast", "枚举值更新成功。")?;

    Ok(Redirect::back())
}

pub async fn destroy(
    Authenticated(actor): Authenticated<User>,
    mut enum_value: EnumValue,
    request: Request,
) -> laravel::Result<Redirect> {
    actor.authorize(EnumValuePolicy::delete, &enum_value).await?;

    db::transaction(async move |_| {
        let description = format!("删除枚举值 {}", enum_value.label);
        let value_id = enum_value.id.to_string();
        update!(enum_value {
            deleted_at: Some(laravel::now())
        })
        .await?;

        audit::record(
            &actor,
            "enums.value.delete",
            Some("EnumValue"),
            Some(value_id),
            description,
            &request,
        )
        .await?;

        Ok(())
    })
    .await?;

    inertia::flash("toast", "枚举值删除成功。")?;

    Ok(Redirect::back())
}

async fn ensure_unique_code(group_id: i64, ignore_id: Option<i64>, code: &str) -> laravel::Result<()> {
    let exists = match ignore_id {
        Some(id) => EnumValue::query()
            .filter(EnumValue::group_id.eq(group_id) & EnumValue::code.eq(code) & EnumValue::id.ne(id))
            .first()
            .await?
            .is_some(),
        None => EnumValue::query()
            .filter(EnumValue::group_id.eq(group_id) & EnumValue::code.eq(code))
            .first()
            .await?
            .is_some(),
    };

    if exists {
        invalid!(code => "该枚举值标识已存在。");
    }

    Ok(())
}
