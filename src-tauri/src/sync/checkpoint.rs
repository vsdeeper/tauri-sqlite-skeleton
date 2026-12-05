use std::path::Path;

use sqlx::sqlite::SqliteConnectOptions;
use sqlx::SqlitePool;

/// 打开文件库执行 WAL checkpoint(TRUNCATE)，把 WAL 合回主库后关闭连接
pub async fn checkpoint(db_path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let options = SqliteConnectOptions::new().filename(db_path);
    let pool = SqlitePool::connect_with(options).await?;
    sqlx::query("PRAGMA wal_checkpoint(TRUNCATE)")
        .execute(&pool)
        .await?;
    pool.close().await;
    Ok(())
}
