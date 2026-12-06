use std::time::Duration;

use tokio::sync::RwLock;

use super::paths::DbTarget;
use super::pool;
use super::DbPool;
use crate::error::AppError;

/// 数据库连接管理器：连接可能缺失，支持有界重试与后台重连，全程不 panic
pub struct DbManager {
    pool: RwLock<Option<DbPool>>,
    target: DbTarget,
}

impl DbManager {
    pub fn new(target: DbTarget) -> Self {
        Self {
            pool: RwLock::new(None),
            target,
        }
    }

    /// 有界重试建立连接并执行迁移；全部失败时返回 Err，调用方决定后续
    pub async fn connect(&self) -> Result<(), AppError> {
        let max_attempts = 3;
        for attempt in 1..=max_attempts {
            match self.try_connect().await {
                Ok(pool) => {
                    *self.pool.write().await = Some(pool);
                    return Ok(());
                }
                Err(err) => {
                    tracing::warn!("数据库连接第 {attempt} 次失败: {err}");
                    if attempt == max_attempts {
                        return Err(err);
                    }
                    tokio::time::sleep(Duration::from_secs(1u64 << attempt)).await;
                }
            }
        }
        // 循环内已覆盖全部成功/失败返回，此处为不会到达的安全兜底
        Err(AppError::DbUnavailable)
    }

    async fn try_connect(&self) -> Result<DbPool, AppError> {
        let options = pool::options_for(&self.target);
        let pool = pool::build_pool(&self.target, options).await?;
        sqlx::migrate!("./migrations").run(&pool).await?;
        Ok(pool)
    }

    /// 取当前连接池；缺失时返回 DbUnavailable
    pub async fn get_pool(&self) -> Result<DbPool, AppError> {
        self.pool
            .read()
            .await
            .clone()
            .ok_or(AppError::DbUnavailable)
    }

    /// 真实可达性：无池直接 false；有池时执行 SELECT 1 确认数据库可连通
    pub async fn is_connected(&self) -> bool {
        let Some(pool) = self.pool.read().await.clone() else {
            return false;
        };
        sqlx::query("SELECT 1").execute(&pool).await.is_ok()
    }

    /// 在主连接池执行 WAL checkpoint(TRUNCATE)，把 WAL 合回主库
    pub async fn checkpoint(&self) -> Result<(), AppError> {
        let pool = self.get_pool().await?;
        sqlx::query("PRAGMA wal_checkpoint(TRUNCATE)")
            .execute(&pool)
            .await?;
        Ok(())
    }

    /// 关闭并丢弃连接池以释放文件占用，调用方负责后续 connect 重连
    pub async fn close(&self) -> Result<(), AppError> {
        let mut guard = self.pool.write().await;
        if let Some(pool) = guard.take() {
            pool.close().await;
        }
        Ok(())
    }

    /// 当前数据库目标（文件路径或内存）
    pub fn target(&self) -> &DbTarget {
        &self.target
    }

    /// 后台重连循环：未连接时周期性尝试，成功后退出
    pub async fn reconnect_loop(&self) {
        let mut interval = tokio::time::interval(Duration::from_secs(5));
        loop {
            interval.tick().await;
            if self.is_connected().await {
                return;
            }
            match self.connect().await {
                Ok(()) => {
                    tracing::info!("数据库重连成功");
                    return;
                }
                Err(err) => tracing::warn!("后台重连失败: {err}"),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn no_connection_returns_unavailable() {
        let manager = DbManager::new(DbTarget::Memory);
        assert!(!manager.is_connected().await);
        assert!(matches!(
            manager.get_pool().await,
            Err(AppError::DbUnavailable)
        ));
    }
}
