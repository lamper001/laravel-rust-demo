use laravel::auth::Authenticated;
use laravel::cache::CacheManager;
use laravel::container::Inject;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::models::User;

#[derive(Serialize)]
pub struct CacheStore {
    pub name: String,
    pub is_default: bool,
}

#[derive(Serialize, db::FromRow)]
pub struct CacheEntry {
    pub key: String,
    pub value: String,
}

#[laravel::query]
#[derive(Serialize)]
pub struct Filters {
    #[validate(max_length(200))]
    pub search: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct DeleteCacheKey {
    #[validate(required, max_length(255))]
    pub key: String,
}

pub async fn index(
    _actor: Authenticated<User>,
    cache: Inject<CacheManager>,
    Query(filters): Query<Filters>,
) -> laravel::Result<Page> {
    let default_name = cache.default_store_name().to_owned();
    let stores: Vec<CacheStore> = cache
        .store_names()
        .into_iter()
        .map(|name| CacheStore {
            is_default: name == default_name,
            name,
        })
        .collect();

    let pattern = filters
        .search
        .as_deref()
        .map(|term| format!("%{term}%"))
        .unwrap_or_else(|| "%".to_owned());

    let entries: Vec<CacheEntry> =
        db::query!("SELECT `key`, `value` FROM cache WHERE `key` LIKE {pattern} ORDER BY `key` LIMIT 200")
            .select_as::<CacheEntry>()
            .await?;

    Ok(inertia::render(
        "Admin/Cache/Index",
        props! { stores, entries, filters },
    ))
}

pub async fn clear(
    _actor: Authenticated<User>,
    cache: Inject<CacheManager>,
    Params(store): Params<String>,
) -> laravel::Result<Redirect> {
    match cache.store(&store) {
        Ok(repo) => {
            repo.flush().await?;
            inertia::flash("toast", format!("缓存存储 {store} 已清空。"))?;
        }
        Err(_) => {
            inertia::flash("toast", format!("未知缓存存储: {store}。"))?;
        }
    }

    Ok(Redirect::back())
}

pub async fn destroy(_actor: Authenticated<User>, Valid(form): Valid<DeleteCacheKey>) -> laravel::Result<Redirect> {
    let key = form.key.as_str();

    db::query!("DELETE FROM cache WHERE `key` = {key}").delete().await?;
    inertia::flash("toast", "缓存键已删除。")?;

    Ok(Redirect::back())
}
