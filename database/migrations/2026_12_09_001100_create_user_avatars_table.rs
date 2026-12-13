use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    // 头像单独一张表,按需加载,避免每次查询用户都带上大块二进制。
    tx.query(
        "CREATE TABLE user_avatars (
            user_id BIGINT NOT NULL PRIMARY KEY,
            avatar LONGBLOB NULL,
            avatar_type VARCHAR(255) NULL
        )",
    )
    .statement()
    .await?;

    Ok(())
}
