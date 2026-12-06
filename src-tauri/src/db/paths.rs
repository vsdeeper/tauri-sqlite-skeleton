use std::path::{Path, PathBuf};

use crate::error::{AppError, AppResult};

/// 主库文件名
pub const DB_FILE_NAME: &str = "app.db";
/// 同步数据文件名（云盘目录配置 + 最近同步状态）
pub const SYNC_FILE_NAME: &str = "sync.json";
/// 旧版本机配置文件名，仅用于一次性迁移
pub const LEGACY_CONFIG_FILE_NAME: &str = "local-config.json";

/// 数据库目标：文件库或内存库（测试用）
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DbTarget {
    File(PathBuf),
    Memory,
}

impl DbTarget {
    pub fn file_path(&self) -> Option<&Path> {
        match self {
            DbTarget::File(path) => Some(path),
            DbTarget::Memory => None,
        }
    }
}

/// 解析后的路径集合
#[derive(Debug, Clone)]
pub struct ResolvedPaths {
    pub data_dir: PathBuf,
    pub target: DbTarget,
    pub sync_path: PathBuf,
    pub legacy_config_path: PathBuf,
}

/// 解析数据目录，优先级：
/// 1. `DATABASE_URL`：直接指定库文件（含 `sqlite::memory:`）
/// 2. 默认直接用基础目录，库文件与同步数据均放在 identifier 根目录
pub fn resolve_paths(base_dir: &Path) -> AppResult<ResolvedPaths> {
    let sync_path = base_dir.join(SYNC_FILE_NAME);

    if let Ok(url) = std::env::var("DATABASE_URL") {
        let target = parse_database_url(url.trim())?;
        let data_dir = match &target {
            DbTarget::File(path) => path
                .parent()
                .map(Path::to_path_buf)
                .unwrap_or_else(|| base_dir.to_path_buf()),
            DbTarget::Memory => base_dir.to_path_buf(),
        };
        return Ok(ResolvedPaths {
            data_dir,
            target,
            sync_path,
            legacy_config_path: base_dir.join(LEGACY_CONFIG_FILE_NAME),
        });
    }

    Ok(ResolvedPaths {
        target: DbTarget::File(base_dir.join(DB_FILE_NAME)),
        sync_path,
        data_dir: base_dir.to_path_buf(),
        legacy_config_path: base_dir.join(LEGACY_CONFIG_FILE_NAME),
    })
}

/// 把 DATABASE_URL 解析为数据库目标
fn parse_database_url(url: &str) -> AppResult<DbTarget> {
    if url == "sqlite::memory:" || url == ":memory:" {
        return Ok(DbTarget::Memory);
    }
    let stripped = url
        .strip_prefix("sqlite://")
        .or_else(|| url.strip_prefix("sqlite:"))
        .unwrap_or(url);
    // 去掉查询参数与 file: 前缀
    let without_query = stripped.split('?').next().unwrap_or(stripped);
    let path_str = without_query.strip_prefix("file:").unwrap_or(without_query);
    if path_str.is_empty() {
        return Err(AppError::Config("DATABASE_URL 未包含有效路径".to_string()));
    }
    Ok(DbTarget::File(PathBuf::from(path_str)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_memory_url() {
        assert_eq!(
            parse_database_url("sqlite::memory:").unwrap(),
            DbTarget::Memory
        );
        assert_eq!(parse_database_url(":memory:").unwrap(), DbTarget::Memory);
    }

    #[test]
    fn parses_plain_file_path() {
        let target = parse_database_url("C:/tmp/app.db").unwrap();
        assert_eq!(target, DbTarget::File(PathBuf::from("C:/tmp/app.db")));
    }

    #[test]
    fn strips_sqlite_scheme_and_query() {
        let target = parse_database_url("sqlite:///tmp/app.db?mode=rwc").unwrap();
        assert_eq!(target, DbTarget::File(PathBuf::from("/tmp/app.db")));
    }
}
