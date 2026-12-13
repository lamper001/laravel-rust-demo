use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::actions::dict;
use crate::models::{LoginLog, LoginLogPolicy, User};

#[laravel::query]
#[derive(Serialize)]
pub struct Filters {
    #[validate(max_length(100))]
    pub search: Option<String>,
    #[validate(one_of("login", "failed", "logout"))]
    pub event: Option<String>,
    #[default = 1]
    #[validate(min_value(1))]
    pub page: u32,
}

pub async fn index(Authenticated(actor): Authenticated<User>, Query(filters): Query<Filters>) -> laravel::Result<Page> {
    actor.authorize(LoginLogPolicy::view_any, ()).await?;

    let query = LoginLog::query()
        .filter(
            filters
                .search
                .as_ref()
                .map(|term| LoginLog::email.contains(term) | LoginLog::event.contains(term)),
        )
        .filter(filters.event.as_ref().map(|event| LoginLog::event.eq(event)));

    let logs = query
        .order_by(LoginLog::created_at.desc())
        .order_by(LoginLog::id.desc())
        .paginate(15)
        .await?
        .appends(&filters);

    let event_options = dict::options(dict::LOGIN_EVENT).await?;

    Ok(inertia::render(
        "Admin/LoginLogs/Index",
        props! { logs, filters, eventOptions => event_options },
    ))
}

pub async fn show(Authenticated(actor): Authenticated<User>, log: LoginLog) -> laravel::Result<Page> {
    actor.authorize(LoginLogPolicy::view, &log).await?;

    let event_options = dict::options(dict::LOGIN_EVENT).await?;

    Ok(inertia::render(
        "Admin/LoginLogs/Show",
        props! { log, eventOptions => event_options },
    ))
}
