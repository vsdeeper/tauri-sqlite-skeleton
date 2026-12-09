use std::path::{Path, PathBuf};

use crate::error::{AppError, AppResult};

/// 主库文件名
pub const DB_FILE_NAME: &str = "app.db";
/// pull 换库前的本地库备份，回滚用
pub const DB_BACKUP_FILE_NAME: &str = "app.db.bak";
/// pull 换库时的临时文件
pub const DB_PARTIAL_FILE_NAME: &str = "app.db.partial";
/// 同步数据文件名（云盘目录配置 + 最近同步状态）
pub const SYNC_FILE_NAME: &str = "sync.json";
/// 旧版本机配置文件名，仅用于一次性迁移
pub const LEGACY_CONFIG_FILE_NAME: &str = "local-config.json";
/// 前端设置文件名（plugin-store），属于本机偏好，不参与同步
pub const SETTINGS_FILE_NAME: &str = "settings.json";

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
/// 1. `DATABASE_URL`：只覆盖库文件位置（含 `sqlite::memory:`），数据目录不变；
/// 2. 默认：`<应用数据目录>/app.db`，同步数据与本机设置都放在应用数据目录根下。
///
/// 数据目录不跟随库文件走，避免一个环境变量把任意目录纳入镜像与删除范围。
pub fn resolve_paths(base_dir: &Path) -> AppResult<ResolvedPaths> {
    resolve_with_database_url(base_dir, std::env::var("DATABASE_URL").ok().as_deref())
}

fn resolve_with_database_url(
    base_dir: &Path,
    database_url: Option<&str>,
) -> AppResult<ResolvedPaths> {
    let target = match database_url {
        Some(url) => parse_database_url(url.trim())?,
        None => DbTarget::File(base_dir.join(DB_FILE_NAME)),
    };
    Ok(ResolvedPaths {
        data_dir: base_dir.to_path_buf(),
        target,
        sync_path: base_dir.join(SYNC_FILE_NAME),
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

    #[test]
    fn database_url_only_overrides_db_file() {
        let base = PathBuf::from("C:/data/app");
        let paths = resolve_with_database_url(&base, Some("C:/other/place/x.db")).unwrap();

        assert_eq!(
            paths.target,
            DbTarget::File(PathBuf::from("C:/other/place/x.db"))
        );
        // 数据目录与同步文件仍固定在应用数据目录
        assert_eq!(paths.data_dir, base);
        assert_eq!(paths.sync_path, base.join(SYNC_FILE_NAME));
        assert_eq!(paths.legacy_config_path, base.join(LEGACY_CONFIG_FILE_NAME));
    }

    #[test]
    fn defaults_to_app_data_dir() {
        let base = PathBuf::from("C:/data/app");
        let paths = resolve_with_database_url(&base, None).unwrap();

        assert_eq!(paths.target, DbTarget::File(base.join(DB_FILE_NAME)));
        assert_eq!(paths.data_dir, base);
    }
}
