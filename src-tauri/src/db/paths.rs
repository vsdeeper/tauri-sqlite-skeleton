use std::fs;
use std::path::{Path, PathBuf};

use crate::error::{AppError, AppResult};

/// 主库文件名
pub const DB_FILE_NAME: &str = "app.db";
/// pull 换库前的本地库备份，回滚用
pub const DB_BACKUP_FILE_NAME: &str = "app.db.bak";
/// pull 换库时的临时文件
pub const DB_PARTIAL_FILE_NAME: &str = "app.db.partial";
/// push 时用 VACUUM INTO 在本地生成的一致性快照，复制到云盘后删除
pub const DB_SNAPSHOT_TMP_FILE_NAME: &str = "app.db.snapshot";
/// 同步数据文件名（云盘目录配置 + 最近同步状态），放在应用数据根，不参与镜像
pub const SYNC_FILE_NAME: &str = "sync.json";
/// 前端设置文件名（plugin-store），属于本机偏好，放在应用数据根
pub const SETTINGS_FILE_NAME: &str = "settings.json";
/// 云盘同步目录标记：只有带标记的目录才允许镜像，防止误选目录后被镜像删除
pub const SYNC_MARKER_FILE_NAME: &str = ".app-sync";
/// 可同步工作区目录名：库与使用中产生的资源放这里，镜像只针对该目录
pub const SYNCABLE_DIR_NAME: &str = "data";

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
    /// 应用数据根：settings.json、sync.json、窗口状态等本机私有文件
    pub app_dir: PathBuf,
    /// 可同步工作区（`app_dir/data`）：主库与资源文件
    pub data_dir: PathBuf,
    pub target: DbTarget,
    /// 同步状态文件，固定在应用数据根
    pub sync_path: PathBuf,
}

/// 解析路径，优先级：
/// 1. `DATABASE_URL`：只覆盖库文件位置（含 `sqlite::memory:`），应用数据根与可同步目录不变；
/// 2. 默认：库在 `<应用数据根>/data/app.db`，本机设置与 sync.json 在应用数据根。
///
/// 可同步目录不跟随库文件走，避免一个环境变量把任意目录纳入镜像与删除范围。
pub fn resolve_paths(base_dir: &Path) -> AppResult<ResolvedPaths> {
    let paths = resolve_with_database_url(base_dir, std::env::var("DATABASE_URL").ok().as_deref())?;
    fs::create_dir_all(&paths.data_dir).map_err(|err| {
        AppError::Config(format!(
            "创建可同步数据目录 {} 失败: {err}",
            paths.data_dir.display()
        ))
    })?;
    Ok(paths)
}

fn resolve_with_database_url(
    base_dir: &Path,
    database_url: Option<&str>,
) -> AppResult<ResolvedPaths> {
    let app_dir = base_dir.to_path_buf();
    let data_dir = app_dir.join(SYNCABLE_DIR_NAME);
    let target = match database_url {
        Some(url) => parse_database_url(url.trim())?,
        None => DbTarget::File(data_dir.join(DB_FILE_NAME)),
    };
    Ok(ResolvedPaths {
        app_dir: app_dir.clone(),
        data_dir,
        target,
        sync_path: app_dir.join(SYNC_FILE_NAME),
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
        let base = PathBuf::from("C:/app-root");
        let paths = resolve_with_database_url(&base, Some("C:/other/place/x.db")).unwrap();

        assert_eq!(
            paths.target,
            DbTarget::File(PathBuf::from("C:/other/place/x.db"))
        );
        // 应用数据根、可同步目录与 sync.json 仍固定在应用数据根
        assert_eq!(paths.app_dir, base);
        assert_eq!(paths.data_dir, base.join(SYNCABLE_DIR_NAME));
        assert_eq!(paths.sync_path, base.join(SYNC_FILE_NAME));
    }

    #[test]
    fn defaults_to_syncable_subdir() {
        let base = PathBuf::from("C:/app-root");
        let paths = resolve_with_database_url(&base, None).unwrap();

        assert_eq!(paths.app_dir, base);
        assert_eq!(paths.data_dir, base.join(SYNCABLE_DIR_NAME));
        assert_eq!(
            paths.target,
            DbTarget::File(base.join(SYNCABLE_DIR_NAME).join(DB_FILE_NAME))
        );
        assert_eq!(paths.sync_path, base.join(SYNC_FILE_NAME));
    }
}
