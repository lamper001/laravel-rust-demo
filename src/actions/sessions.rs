use std::collections::HashSet;
use std::time::Duration;

use laravel::db::{self, col};
use laravel::time::Timestamp;

/// 当前有活跃会话（未过期）的用户 ID 集合。
pub async fn online_user_ids() -> laravel::Result<HashSet<i64>> {
    let lifetime: Duration = laravel::config().session.lifetime.into();
    let idle_since = laravel::now()
        .timestamp()
        .checked_sub(lifetime)
        .unwrap_or(Timestamp::MIN);

    let ids = db::table("sessions")
        .filter(col("user_id").is_not_null() & col("last_activity").ge(idle_since))
        .pluck::<i64>("user_id")
        .await?;

    Ok(ids.into_iter().collect())
}

/// 删除某用户的全部会话，使其立即下线。
pub async fn kick(user_id: i64) -> laravel::Result<()> {
    db::table("sessions")
        .filter(col("user_id").eq(user_id))
        .delete()
        .await?;

    Ok(())
}
