use std::fs;
use std::path::{Path, PathBuf};

use crate::db::paths::ResolvedPaths;
use crate::dto::sync::SyncDataDto;
use crate::error::{AppError, AppResult};

use super::data::SyncData;

/// 启动时确保 `sync.json` 存在并清理旧配置。
/// 初始化放在启动阶段，`get_data` 就能保持纯读，不再由查询接口触发写盘。
pub fn ensure_initialized(paths: &ResolvedPaths) -> AppResult<()> {
    let has_sync = paths.sync_path.exists();
    let has_legacy = paths.legacy_config_path.exists();
    if has_sync && !has_legacy {
        return Ok(());
    }

    let data = SyncData::load(&paths.sync_path, &paths.legacy_config_path);
    data.save(&paths.sync_path)?;

    if has_legacy {
        if let Err(err) = fs::remove_file(&paths.legacy_config_path) {
            tracing::warn!(
                "清理旧配置 {} 失败: {err}",
                paths.legacy_config_path.display()
            );
        }
    }
    Ok(())
}

/// 读取同步数据（纯读，不写文件）
pub fn get_data(paths: &ResolvedPaths) -> AppResult<SyncDataDto> {
    Ok(SyncData::load(&paths.sync_path, &paths.legacy_config_path).to_dto())
}

/// 更新云盘同步目录，校验通过后落盘
pub fn set_remote_dir(paths: &ResolvedPaths, raw: &str) -> AppResult<SyncDataDto> {
    let value = validate_remote_dir(raw, &paths.data_dir)?;
    let mut data = SyncData::load(&paths.sync_path, &paths.legacy_config_path);
    data.set_remote_dir(value);
    data.save(&paths.sync_path)?;
    Ok(data.to_dto())
}

/// 校验云盘目录：必填、绝对路径、不落在应用数据目录内、目录必须真实存在
fn validate_remote_dir(raw: &str, data_dir: &Path) -> AppResult<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::InvalidArgument("请选择云盘同步地址".to_string()));
    }
    let path = PathBuf::from(trimmed);
    if !path.is_absolute() {
        return Err(AppError::InvalidArgument(
            "请选择绝对路径，例如 D:\\华为云盘".to_string(),
        ));
    }
    if is_within(&path, data_dir) {
        return Err(AppError::InvalidArgument(
            "同步地址不能放在应用数据目录内".to_string(),
        ));
    }
    if !path.is_dir() {
        return Err(AppError::InvalidArgument(
            "云盘目录不存在，请重新选择".to_string(),
        ));
    }
    Ok(trimmed.to_string())
}

/// 能 canonicalize 就用真实路径，尚未创建时退回字面路径
fn normalized(path: &Path) -> PathBuf {
    fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
}

fn is_within(child: &Path, parent: &Path) -> bool {
    normalized(child).starts_with(normalized(parent))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_empty_remote_dir() {
        let dir = std::env::temp_dir();
        let err = validate_remote_dir("   ", &dir).unwrap_err();
        assert!(matches!(err, AppError::InvalidArgument(_)));
    }

    #[test]
    fn rejects_relative_remote_dir() {
        let dir = std::env::temp_dir();
        assert!(validate_remote_dir("remote", &dir).is_err());
    }

    #[test]
    fn rejects_remote_dir_inside_data_dir() {
        let base = std::env::temp_dir().join(format!("sync-config-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let nested = base.join("remote");
        fs::create_dir_all(&nested).unwrap();
        assert!(validate_remote_dir(&nested.to_string_lossy(), &base).is_err());
        fs::remove_dir_all(&base).unwrap();
    }
}
