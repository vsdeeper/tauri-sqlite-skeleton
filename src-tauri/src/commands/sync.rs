use std::fs;
use std::path::{Path, PathBuf};

use tauri::State;

use crate::error::{AppError, AppResult};
use crate::state::AppState;
use crate::sync;
use crate::sync::{SyncData, SyncPreviewDto};

/// 读取同步数据（云盘目录 + 最近同步状态）；首次读取时生成 sync.json 并清掉旧配置
#[tauri::command]
pub async fn get_sync_data(state: State<'_, AppState>) -> AppResult<SyncData> {
    let paths = &state.resolved;
    let data = SyncData::load(&paths.sync_path, &paths.legacy_config_path);
    // 旧 local-config.json 已并入 sync.json，无条件清理，避免被 mirror 当普通文件
    if paths.legacy_config_path.exists() {
        let _ = fs::remove_file(&paths.legacy_config_path);
    }
    data.save(&paths.sync_path)?;
    Ok(data)
}

/// 更新云盘同步目录，校验通过后落盘
#[tauri::command]
pub async fn set_sync_config(
    remote_data_dir: String,
    state: State<'_, AppState>,
) -> AppResult<SyncData> {
    let paths = &state.resolved;
    let value = validate_remote_dir(&remote_data_dir, &paths.data_dir)?;
    let mut data = SyncData::load(&paths.sync_path, &paths.legacy_config_path);
    data.set_remote_dir(value);
    data.save(&paths.sync_path)?;
    Ok(data)
}

/// 推送本机数据到云盘
#[tauri::command]
pub async fn sync_push(state: State<'_, AppState>) -> AppResult<SyncData> {
    sync::push(&state.db, &state.resolved).await
}

/// 从云盘拉取最新快照覆盖本机
#[tauri::command]
pub async fn sync_pull(state: State<'_, AppState>) -> AppResult<SyncData> {
    sync::pull(&state.db, &state.resolved).await
}

/// 读取同步预览（云盘快照实况 + 本次操作影响），只读不写
#[tauri::command]
pub async fn sync_preview(state: State<'_, AppState>) -> AppResult<SyncPreviewDto> {
    sync::preview(&state.resolved)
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
