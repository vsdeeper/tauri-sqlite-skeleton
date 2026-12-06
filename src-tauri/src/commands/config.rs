use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;
use tauri::State;
use ts_rs::TS;

use crate::config::LocalConfig;
use crate::error::{AppError, AppResult};
use crate::state::AppState;

/// 同步设置 DTO：配置原值直接回填设置页，规则与前端约定一致。
/// `cargo test` 时由 ts-rs 写入前端 bindings，禁止手改生成文件。
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../src/lib/api/bindings/SyncConfigDto.ts")]
pub struct SyncConfigDto {
    /// 当前配置的云盘目录（含初始值，不会为空）
    pub remote_data_dir: String,
}

fn build(config: &LocalConfig) -> SyncConfigDto {
    SyncConfigDto {
        remote_data_dir: config.remote_data_dir.clone(),
    }
}

/// 规范化并校验设置页提交的云盘目录：
/// 必填、绝对路径、不落在应用数据目录内、目录必须真实存在
pub(crate) fn validate_remote_dir(raw: &str, data_dir: &Path) -> AppResult<String> {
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

/// 读取当前同步设置
#[tauri::command]
pub async fn get_sync_config(state: State<'_, AppState>) -> AppResult<SyncConfigDto> {
    let config = LocalConfig::load(&state.resolved.config_path);
    Ok(build(&config))
}

/// 保存同步设置，写入后立即对同步 CLI 生效
#[tauri::command]
pub async fn set_sync_config(
    remote_data_dir: String,
    state: State<'_, AppState>,
) -> AppResult<SyncConfigDto> {
    let value = validate_remote_dir(&remote_data_dir, &state.resolved.data_dir)?;
    let mut config = LocalConfig::load(&state.resolved.config_path);
    config.remote_data_dir = value;
    config
        .save(&state.resolved.config_path)
        .map_err(AppError::Config)?;
    Ok(build(&config))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;

    fn data_dir() -> PathBuf {
        env::temp_dir().join("tauri-sqlite-skeleton-app-data")
    }

    fn existing_dir() -> PathBuf {
        let dir = env::temp_dir().join("cloud-sync-test");
        fs::create_dir_all(&dir).expect("创建测试目录");
        dir
    }

    #[test]
    fn rejects_blank_value() {
        assert!(validate_remote_dir("   ", &data_dir()).is_err());
    }

    #[test]
    fn rejects_relative_path() {
        assert!(validate_remote_dir("cloud/db", &data_dir()).is_err());
    }

    #[test]
    fn rejects_path_inside_data_dir() {
        let inside = data_dir().join("cloud");
        fs::create_dir_all(&inside).expect("创建测试目录");
        assert!(validate_remote_dir(&inside.to_string_lossy(), &data_dir()).is_err());
    }

    #[test]
    fn rejects_nonexistent_directory() {
        let missing = env::temp_dir().join("definitely-missing-cloud-dir");
        assert!(validate_remote_dir(&missing.to_string_lossy(), &data_dir()).is_err());
    }

    #[test]
    fn accepts_existing_absolute_path() {
        let ok = existing_dir();
        let saved = validate_remote_dir(&format!("  {}  ", ok.to_string_lossy()), &data_dir())
            .expect("存在的绝对路径应通过校验");
        assert_eq!(saved, ok.to_string_lossy());
    }
}
