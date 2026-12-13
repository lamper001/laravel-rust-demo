use laravel::model::create;
use laravel::prelude::*;

use crate::models::{AuditLog, User};

pub async fn record(
    actor: &User,
    action: &str,
    target_type: Option<&str>,
    target_id: Option<String>,
    description: impl Into<String>,
    request: &Request,
) -> laravel::Result<()> {
    create!(AuditLog {
        user_id: Some(actor.id),
        user_name: Some(actor.name.clone()),
        action: action.to_owned(),
        method: Some(request.method().to_string()),
        path: Some(request.path().to_owned()),
        params: redacted_params(request),
        request_id: request.id().map(str::to_owned),
        target_type: target_type.map(str::to_owned),
        target_id,
        description: description.into(),
        ip_address: Some(request.ip().to_string()),
        user_agent: request.header("user-agent").map(str::to_owned),
    })
    .await?;

    Ok(())
}

/// 请求参数:有请求体时记录脱敏后的请求体(POST/PUT),否则记录查询串(GET)。
fn redacted_params(request: &Request) -> Option<String> {
    if let Some(body) = request.content().filter(|body| !body.is_empty()) {
        return Some(redact(body));
    }

    request.uri().query().map(str::to_owned)
}

/// 把敏感字段(密码/令牌/密钥)的值替换为 `***`。
fn redact(body: &[u8]) -> String {
    let Ok(mut value) = serde_json::from_slice::<serde_json::Value>(body) else {
        return redact_plain(body);
    };

    redact_json(&mut value);
    value.to_string()
}

fn redact_json(value: &mut serde_json::Value) {
    match value {
        serde_json::Value::Object(map) => {
            for (key, item) in map.iter_mut() {
                if is_sensitive(key) {
                    *item = serde_json::Value::String("***".to_owned());
                } else {
                    redact_json(item);
                }
            }
        }
        serde_json::Value::Array(items) => {
            for item in items {
                redact_json(item);
            }
        }
        _ => {}
    }
}

fn redact_plain(body: &[u8]) -> String {
    let text = String::from_utf8_lossy(body);

    text.split('&')
        .map(|pair| match pair.split_once('=') {
            Some((key, _)) if is_sensitive(key) => format!("{key}=***"),
            _ => pair.to_owned(),
        })
        .collect::<Vec<_>>()
        .join("&")
}

fn is_sensitive(key: &str) -> bool {
    let key = key.to_lowercase();
    ["password", "token", "secret"].iter().any(|word| key.contains(word))
}
