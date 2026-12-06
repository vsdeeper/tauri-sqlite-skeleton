use serde::Serialize;
use thiserror::Error;

/// 应用统一错误；命令返回时序列化为纯文本给前端
#[derive(Debug, Error)]
pub enum AppError {
    #[error("数据库错误: {0}")]
    Database(#[from] sqlx::Error),
    #[error("数据库迁移错误: {0}")]
    Migration(#[from] sqlx::migrate::MigrateError),
    #[error("HTTP 请求错误: {0}")]
    Http(#[from] reqwest::Error),
    #[error("配置错误: {0}")]
    Config(String),
    #[error("无效参数: {0}")]
    InvalidArgument(String),
    #[error("数据库当前不可用，请稍后重试")]
    DbUnavailable,
    #[error("同步错误: {0}")]
    Sync(String),
}

/// 命令返回类型别名
pub type AppResult<T> = Result<T, AppError>;

// Tauri 命令要求错误实现 Serialize，这里直接输出错误文本
impl Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}
