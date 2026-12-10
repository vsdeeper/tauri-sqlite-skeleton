mod config;
mod data;
mod engine;
mod mirror;
mod preview;
mod snapshot;

pub use engine::{pull, push};

use crate::db::paths::ResolvedPaths;
use crate::dto::sync::{SyncDataDto, SyncPreviewDto};
use crate::error::{AppError, AppResult};

/// 读取同步数据（纯读，不写文件）
pub async fn get_data(paths: &ResolvedPaths) -> AppResult<SyncDataDto> {
    let paths = paths.clone();
    blocking(move || config::get_data(&paths)).await
}

/// 更新云盘同步目录，校验通过后落盘
pub async fn set_remote_dir(paths: &ResolvedPaths, raw: String) -> AppResult<SyncDataDto> {
    let paths = paths.clone();
    blocking(move || config::set_remote_dir(&paths, &raw)).await
}

/// 读取同步预览（云盘快照实况 + 本次操作影响），只读不写
pub async fn preview(paths: &ResolvedPaths) -> AppResult<SyncPreviewDto> {
    let paths = paths.clone();
    blocking(move || preview::preview(&paths)).await
}

/// 在阻塞线程池执行文件 IO：云盘占位符读取会触发按需下载，可能长时间阻塞，不能占住 async worker
async fn blocking<T, F>(task: F) -> AppResult<T>
where
    T: Send + 'static,
    F: FnOnce() -> AppResult<T> + Send + 'static,
{
    tokio::task::spawn_blocking(task)
        .await
        .map_err(|err| AppError::Sync(format!("同步任务异常中断: {err}")))?
}
