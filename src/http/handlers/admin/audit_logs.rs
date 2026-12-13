use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::models::{AuditLog, AuditLogPolicy, User};

#[laravel::query]
#[derive(Serialize)]
pub struct Filters {
    #[validate(max_length(100))]
    pub search: Option<String>,
    #[validate(max_length(100))]
    pub action: Option<String>,
    #[default = 1]
    #[validate(min_value(1))]
    pub page: u32,
}

pub async fn index(Authenticated(actor): Authenticated<User>, Query(filters): Query<Filters>) -> laravel::Result<Page> {
    actor.authorize(AuditLogPolicy::view_any, ()).await?;

    let query = AuditLog::query()
        .filter(
            filters
                .search
                .as_ref()
                .map(|term| AuditLog::description.contains(term) | AuditLog::action.contains(term)),
        )
        .filter(filters.action.as_ref().map(|action| AuditLog::action.eq(action)));

    let logs = query
        .order_by(AuditLog::created_at.desc())
        .order_by(AuditLog::id.desc())
        .paginate(15)
        .await?
        .appends(&filters);

    Ok(inertia::render("Admin/AuditLogs/Index", props! { logs, filters }))
}

pub async fn show(Authenticated(actor): Authenticated<User>, log: AuditLog) -> laravel::Result<Page> {
    actor.authorize(AuditLogPolicy::view, &log).await?;

    Ok(inertia::render("Admin/AuditLogs/Show", props! { log }))
}
