use serde::Serialize;

use crate::models::{EnumGroup, EnumValue};

pub const USER_STATUS: &str = "user_status";
pub const LOGIN_EVENT: &str = "login_event";

/// 一个可直接序列化给前端的枚举选项(value = code)。
#[derive(Clone, Serialize)]
pub struct DictOption {
    pub value: String,
    pub label: String,
}

/// 返回某分组下所有「启用」的枚举值(code, label),按 sort_order 排序。按请求缓存。
pub async fn values(group: &str) -> laravel::Result<Vec<(String, String)>> {
    laravel::once_for(group.to_owned(), async |group| {
        let Some(group) = EnumGroup::first_where(EnumGroup::code.eq(&group) & EnumGroup::not_deleted()).await? else {
            return Ok(Vec::new());
        };

        let values = EnumValue::query()
            .filter(EnumValue::group_id.eq(group.id) & EnumValue::is_enabled.eq(true) & EnumValue::not_deleted())
            .order_by(EnumValue::sort_order)
            .order_by(EnumValue::id)
            .get()
            .await?;

        Ok(values.into_iter().map(|value| (value.code, value.label)).collect())
    })
    .await
}

/// 返回某分组下某个 code 的显示名。
pub async fn label(group: &str, code: &str) -> laravel::Result<Option<String>> {
    Ok(values(group)
        .await?
        .into_iter()
        .find(|(c, _)| c == code)
        .map(|(_, label)| label))
}

/// 某分组下是否存在该 code。
pub async fn exists(group: &str, code: &str) -> laravel::Result<bool> {
    Ok(label(group, code).await?.is_some())
}

/// 返回某分组下所有「启用」的枚举选项,便于直接下发给前端下拉/筛选。
pub async fn options(group: &str) -> laravel::Result<Vec<DictOption>> {
    Ok(values(group)
        .await?
        .into_iter()
        .map(|(code, label)| DictOption { value: code, label })
        .collect())
}
