use serde::Serialize;
use thiserror::Error;

/// 应用统一错误；命令返回时序列化为 `{ code, message }` 给前端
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

impl AppError {
    /// 稳定的错误码，前端可按码决定提示、重试或引导
    pub fn code(&self) -> &'static str {
        match self {
            AppError::Database(_) => "database",
            AppError::Migration(_) => "migration",
            AppError::Http(_) => "http",
            AppError::Config(_) => "config",
            AppError::InvalidArgument(_) => "invalid_argument",
            AppError::DbUnavailable => "db_unavailable",
            AppError::Sync(_) => "sync",
        }
    }
}

/// 命令返回类型别名
pub type AppResult<T> = Result<T, AppError>;

/// Tauri 命令要求错误实现 Serialize，这里输出 `{ code, message }`，
/// 前端既能拿到可读文本，也能按 code 分支处理。
impl Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        #[derive(Serialize)]
        struct Payload<'a> {
            code: &'a str,
            message: String,
        }
        Payload {
            code: self.code(),
            message: self.to_string(),
        }
        .serialize(serializer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serializes_code_and_message() {
        let value =
            serde_json::to_value(AppError::InvalidArgument("名称不能为空".to_string())).unwrap();
        assert_eq!(value["code"], "invalid_argument");
        assert_eq!(value["message"], "无效参数: 名称不能为空");
    }
}
