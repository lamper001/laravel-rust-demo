use laravel::db::seeder;
use laravel::model::create;

use crate::models::{EnumGroup, EnumValue};

type ValueSeed = (&'static str, &'static str);
type GroupSeed = (&'static str, &'static str, &'static [ValueSeed]);

const ENUMS: &[GroupSeed] = &[
    ("user_status", "用户状态", &[("active", "启用"), ("disabled", "禁用")]),
    (
        "login_event",
        "登录事件",
        &[("login", "登录成功"), ("failed", "登录失败"), ("logout", "退出登录")],
    ),
];

#[seeder]
pub async fn enums() -> laravel::Result<()> {
    for &(code, name, values) in ENUMS {
        let group = ensure_group(code, name).await?;

        for &(value_code, label) in values {
            ensure_value(group.id, value_code, label).await?;
        }
    }

    Ok(())
}

async fn ensure_group(code: &str, name: &str) -> laravel::Result<EnumGroup> {
    if let Some(group) = EnumGroup::first_where(EnumGroup::code.eq(code)).await? {
        return Ok(group);
    }

    create!(EnumGroup {
        code,
        name,
        is_system: true,
    })
    .await
}

async fn ensure_value(group_id: i64, code: &str, label: &str) -> laravel::Result<()> {
    if EnumValue::first_where(EnumValue::group_id.eq(group_id) & EnumValue::code.eq(code))
        .await?
        .is_some()
    {
        return Ok(());
    }

    create!(EnumValue {
        group_id,
        code,
        label,
        sort_order: 0,
        is_enabled: true,
    })
    .await?;

    Ok(())
}
