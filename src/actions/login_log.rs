use laravel::model::create;
use laravel::prelude::*;

use crate::models::LoginLog;

pub async fn record(
    email: &str,
    user_id: Option<i64>,
    user_name: Option<&str>,
    event: &str,
    successful: bool,
    request: &Request,
) -> laravel::Result<()> {
    create!(LoginLog {
        user_id,
        user_name: user_name.map(str::to_owned),
        email: email.to_lowercase(),
        event: event.to_owned(),
        successful,
        ip_address: Some(request.ip().to_string()),
        user_agent: request.header("user-agent").map(str::to_owned),
    })
    .await?;

    Ok(())
}
