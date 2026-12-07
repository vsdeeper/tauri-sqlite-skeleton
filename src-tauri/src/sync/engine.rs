use std::fs;
use std::path::{Path, PathBuf};

use crate::db::manager::DbManager;
use crate::db::paths::{ResolvedPaths, DB_FILE_NAME};
use crate::error::{AppError, AppResult};

use super::data::{SyncData, SyncDirection};
use super::mirror;
use super::snapshot;

/// 推送：本地数据 → 云盘新快照，返回更新后的同步数据
pub async fn push(manager: &DbManager, paths: &ResolvedPaths) -> AppResult<SyncData> {
    match run_push(manager, paths).await {
        Ok(snapshot_name) => persist(paths, |data| {
            data.record_success(SyncDirection::Push, snapshot_name)
        }),
        Err(err) => fail(paths, SyncDirection::Push, err),
    }
}

/// 拉取：云盘最新快照 → 本地库，返回更新后的同步数据
pub async fn pull(manager: &DbManager, paths: &ResolvedPaths) -> AppResult<SyncData> {
    let result = run_pull(manager, paths).await;
    // 连接池可能已被关闭，无论成败都确保重连
    if !manager.is_connected().await {
        if let Err(err) = manager.connect().await {
            tracing::warn!("同步后数据库重连失败: {err}");
        }
    }
    match result {
        Ok(snapshot_name) => persist(paths, |data| {
            data.record_success(SyncDirection::Pull, snapshot_name)
        }),
        Err(err) => fail(paths, SyncDirection::Pull, err),
    }
}

/// 推送编排：先 checkpoint 合并 WAL，再镜像文件并写快照
async fn run_push(manager: &DbManager, paths: &ResolvedPaths) -> AppResult<String> {
    let local_db = paths
        .target
        .file_path()
        .ok_or_else(|| AppError::Sync("内存库不支持同步".to_string()))?;
    if !local_db.exists() {
        return Err(AppError::Sync(format!(
            "本地库不存在: {}",
            local_db.display()
        )));
    }

    let data = SyncData::load(&paths.sync_path, &paths.legacy_config_path);
    let remote_dir = PathBuf::from(data.remote_data_dir.trim());
    if !remote_dir.is_dir() {
        return Err(AppError::Sync(format!(
            "云盘目录不存在: {}",
            remote_dir.display()
        )));
    }

    // 应用在跑也先把 WAL 合回主库，保证快照完整
    manager.checkpoint().await?;

    mirror::mirror(&paths.data_dir, &remote_dir).map_err(io_to_sync)?;

    let name = snapshot::allocate_name(|candidate| remote_dir.join(candidate).exists());
    fs::copy(local_db, remote_dir.join(&name)).map_err(io_to_sync)?;

    for old in snapshot::prunable(&read_dir_names(&remote_dir), snapshot::SNAPSHOT_KEEP) {
        let _ = fs::remove_file(remote_dir.join(&old));
    }
    Ok(name)
}

/// 拉取编排：先关闭连接池释放占用，再镜像并用最新快照替换本地库
async fn run_pull(manager: &DbManager, paths: &ResolvedPaths) -> AppResult<String> {
    let local_db = paths
        .target
        .file_path()
        .ok_or_else(|| AppError::Sync("内存库不支持同步".to_string()))?;

    let data = SyncData::load(&paths.sync_path, &paths.legacy_config_path);
    let remote_dir = PathBuf::from(data.remote_data_dir.trim());
    if !remote_dir.is_dir() {
        return Err(AppError::Sync(format!(
            "云盘目录不存在: {}",
            remote_dir.display()
        )));
    }

    let names = read_dir_names(&remote_dir);
    let remote_name = match snapshot::pick_latest(&names) {
        Some(name) => name,
        None => {
            let legacy = remote_dir.join(DB_FILE_NAME);
            if legacy.exists() {
                DB_FILE_NAME.to_string()
            } else {
                return Err(AppError::Sync("云盘上没有任何快照".to_string()));
            }
        }
    };

    // 释放本地库占用，后续镜像与替换才能在 Windows 上成功
    manager.close().await?;

    mirror::mirror(&remote_dir, &paths.data_dir).map_err(io_to_sync)?;

    let tmp = PathBuf::from(format!("{}.partial", local_db.to_string_lossy()));
    fs::copy(remote_dir.join(&remote_name), &tmp).map_err(io_to_sync)?;
    fs::rename(&tmp, local_db).map_err(io_to_sync)?;

    Ok(remote_name)
}

/// 应用一次状态变更并落盘，返回最新同步数据
fn persist(paths: &ResolvedPaths, mutate: impl FnOnce(&mut SyncData)) -> AppResult<SyncData> {
    let mut data = SyncData::load(&paths.sync_path, &paths.legacy_config_path);
    mutate(&mut data);
    data.save(&paths.sync_path)?;
    Ok(data)
}

/// 记录失败状态并落盘，再把原错误返回前端
fn fail(paths: &ResolvedPaths, direction: SyncDirection, err: AppError) -> AppResult<SyncData> {
    let mut data = SyncData::load(&paths.sync_path, &paths.legacy_config_path);
    data.record_failure(direction, err.to_string());
    let _ = data.save(&paths.sync_path);
    Err(err)
}

/// 列出目录下的文件名（仅文件）。用 DirEntry::file_type 而非 Path::is_file，
/// 避免 follow 云盘 reparse point 触发网络访问而阻塞
pub(crate) fn read_dir_names(dir: &Path) -> Vec<String> {
    fs::read_dir(dir)
        .map(|entries| {
            entries
                .filter_map(|entry| entry.ok())
                .filter(|entry| entry.file_type().map(|ft| ft.is_file()).unwrap_or(false))
                .filter_map(|entry| entry.file_name().to_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

fn io_to_sync(err: std::io::Error) -> AppError {
    AppError::Sync(err.to_string())
}
