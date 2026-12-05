use std::path::{Path, PathBuf};

use crate::config::LocalConfig;
use crate::error::{AppError, AppResult};

/// 数据目录固定名
pub const DATA_DIR_NAME: &str = "data";
/// 主库文件名
pub const DB_FILE_NAME: &str = "app.db";
/// 本机配置文件名
pub const CONFIG_FILE_NAME: &str = "local-config.json";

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
    pub config_path: PathBuf,
}

/// 解析数据目录，优先级：
/// 1. `DATABASE_URL`：直接指定库文件（含 `sqlite::memory:`）
/// 2. `local-config.json` 的 `dataDir`（相对路径相对基础目录解析）
/// 3. 默认 `<base_dir>/data`
pub fn resolve_paths(base_dir: &Path) -> AppResult<ResolvedPaths> {
    let default_data_dir = base_dir.join(DATA_DIR_NAME);
    let config_path = default_data_dir.join(CONFIG_FILE_NAME);
    let local_config = LocalConfig::load(&config_path);

    if let Ok(url) = std::env::var("DATABASE_URL") {
        let target = parse_database_url(url.trim())?;
        let data_dir = match &target {
            DbTarget::File(path) => path
                .parent()
                .map(Path::to_path_buf)
                .unwrap_or_else(|| default_data_dir.clone()),
            DbTarget::Memory => default_data_dir.clone(),
        };
        return Ok(ResolvedPaths {
            data_dir,
            target,
            config_path,
        });
    }

    let data_dir = match local_config.data_dir_nonempty() {
        Some(dir) => {
            let candidate = PathBuf::from(dir);
            if candidate.is_absolute() {
                candidate
            } else {
                base_dir.join(candidate)
            }
        }
        None => default_data_dir,
    };

    Ok(ResolvedPaths {
        target: DbTarget::File(data_dir.join(DB_FILE_NAME)),
        config_path,
        data_dir,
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
