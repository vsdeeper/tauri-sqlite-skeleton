use std::fs;
use std::path::{Path, PathBuf};

use crate::db::manager::DbManager;
use crate::db::paths::{ResolvedPaths, DB_BACKUP_FILE_NAME, DB_FILE_NAME};
use crate::dto::sync::{SyncDataDto, SyncDirection};
use crate::error::{AppError, AppResult};

use super::data::SyncData;
use super::{mirror, snapshot};

/// 推送：本地数据 → 云盘新快照，返回更新后的同步数据
pub async fn push(manager: &DbManager, paths: &ResolvedPaths) -> AppResult<SyncDataDto> {
    match run_push(manager, paths).await {
        Ok((snapshot_name, schema_version)) => persist(paths, |data| {
            data.record_success(SyncDirection::Push, snapshot_name, schema_version)
        }),
        Err(err) => fail(paths, SyncDirection::Push, err),
    }
}

/// 拉取：云盘最新快照 → 本地库，返回更新后的同步数据
pub async fn pull(manager: &DbManager, paths: &ResolvedPaths) -> AppResult<SyncDataDto> {
    let result = run_pull(manager, paths).await;
    // 连接池可能已被关闭，无论成败都确保重连
    if !manager.is_connected().await {
        if let Err(err) = manager.connect().await {
            tracing::warn!("同步后数据库重连失败: {err}");
        }
    }
    match result {
        Ok((snapshot_name, schema_version)) => persist(paths, |data| {
            data.record_success(SyncDirection::Pull, snapshot_name, schema_version)
        }),
        Err(err) => fail(paths, SyncDirection::Pull, err),
    }
}

/// 推送编排：先 checkpoint 合并 WAL，再镜像文件并写快照
async fn run_push(manager: &DbManager, paths: &ResolvedPaths) -> AppResult<(String, Option<u32>)> {
    let local_db = local_db_path(paths)?;
    if !local_db.exists() {
        return Err(AppError::Sync(format!(
            "本地库不存在: {}",
            local_db.display()
        )));
    }

    let data = SyncData::load(&paths.sync_path, &paths.legacy_config_path);
    let remote_dir = remote_dir_of(&data)?;

    // 应用在跑也先把 WAL 合回主库，保证快照完整
    manager.checkpoint().await?;

    mirror::mirror(&paths.data_dir, &remote_dir).map_err(io_to_sync)?;

    let name = snapshot::allocate_name(|candidate| remote_dir.join(candidate).exists())?;
    fs::copy(local_db, remote_dir.join(&name)).map_err(io_to_sync)?;

    for old in snapshot::prunable(&read_dir_names(&remote_dir), snapshot::SNAPSHOT_KEEP) {
        let _ = fs::remove_file(remote_dir.join(&old));
    }

    let schema_version = current_schema_version(manager).await;
    Ok((name, schema_version))
}

/// 拉取编排：先备份并关闭连接池释放占用，再镜像并用最新快照替换本地库
async fn run_pull(manager: &DbManager, paths: &ResolvedPaths) -> AppResult<(String, Option<u32>)> {
    let local_db = local_db_path(paths)?;
    let data = SyncData::load(&paths.sync_path, &paths.legacy_config_path);
    let remote_dir = remote_dir_of(&data)?;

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

    // 旧版应用拉取新版库会让迁移失败、重连循环永远失败，提前拦下
    let local_schema = current_schema_version(manager).await;
    if let (Some(remote_schema), Some(local_schema)) = (data.schema_version, local_schema) {
        if remote_schema > local_schema {
            return Err(AppError::Sync(format!(
                "云盘快照由更高版本应用生成（schema {remote_schema} > 本地 {local_schema}），请先升级应用"
            )));
        }
    }

    // 换库不可逆，先留一份本机备份作为回滚点
    let backup = paths.data_dir.join(DB_BACKUP_FILE_NAME);
    if local_db.exists() {
        fs::copy(local_db, &backup).map_err(|err| {
            AppError::Sync(format!("备份本地库到 {} 失败: {err}", backup.display()))
        })?;
    }

    // 释放本地库占用，后续镜像与替换才能在 Windows 上成功
    manager.close().await?;

    if let Err(err) = mirror::mirror(&remote_dir, &paths.data_dir) {
        return Err(pull_error(format!("镜像云盘数据失败: {err}"), &backup));
    }

    let tmp = PathBuf::from(format!("{}.partial", local_db.to_string_lossy()));
    if let Err(err) = fs::copy(remote_dir.join(&remote_name), &tmp) {
        return Err(pull_error(format!("复制云盘快照失败: {err}"), &backup));
    }
    if let Err(err) = fs::rename(&tmp, local_db) {
        let _ = fs::remove_file(&tmp);
        return Err(pull_error(format!("替换本地库失败: {err}"), &backup));
    }

    Ok((remote_name, data.schema_version.or(local_schema)))
}

/// 取文件库路径；内存库不支持同步
fn local_db_path(paths: &ResolvedPaths) -> AppResult<&Path> {
    paths
        .target
        .file_path()
        .ok_or_else(|| AppError::Sync("内存库不支持同步".to_string()))
}

/// 解析并校验云盘目录：未配置与不存在分开提示
fn remote_dir_of(data: &SyncData) -> AppResult<PathBuf> {
    let raw = data.remote_data_dir.trim();
    if raw.is_empty() {
        return Err(AppError::Sync("请先选择云盘同步目录".to_string()));
    }
    let dir = PathBuf::from(raw);
    if !dir.is_dir() {
        return Err(AppError::Sync(format!("云盘目录不存在: {}", dir.display())));
    }
    Ok(dir)
}

/// 当前库已应用的最大迁移版本，用于和云端快照版本比较
async fn current_schema_version(manager: &DbManager) -> Option<u32> {
    let pool = manager.get_pool().await.ok()?;
    sqlx::query_scalar::<_, i64>("SELECT COALESCE(MAX(version), 0) FROM _sqlx_migrations")
        .fetch_one(&pool)
        .await
        .ok()
        .map(|version| version as u32)
}

/// 应用一次状态变更并落盘，返回最新同步数据
fn persist(paths: &ResolvedPaths, mutate: impl FnOnce(&mut SyncData)) -> AppResult<SyncDataDto> {
    let mut data = SyncData::load(&paths.sync_path, &paths.legacy_config_path);
    mutate(&mut data);
    data.save(&paths.sync_path)?;
    Ok(data.to_dto())
}

/// 记录失败状态并落盘，再把原错误返回前端
fn fail(paths: &ResolvedPaths, direction: SyncDirection, err: AppError) -> AppResult<SyncDataDto> {
    let mut data = SyncData::load(&paths.sync_path, &paths.legacy_config_path);
    data.record_failure(direction, err.to_string());
    let _ = data.save(&paths.sync_path);
    Err(err)
}

/// 拉取失败时把备份位置带进错误，用户可据此手工回滚
fn pull_error(message: String, backup: &Path) -> AppError {
    AppError::Sync(format!(
        "{message}；换库前已备份本地库到 {}，可手工回滚",
        backup.display()
    ))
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

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use super::*;
    use crate::db::paths::DbTarget;

    fn temp_dir(tag: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("sync-engine-test-{}-{tag}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// 构造数据目录与云盘目录，并把云盘目录写进 sync.json
    fn build_paths(base: &Path, remote: &Path) -> ResolvedPaths {
        let sync_path = base.join("sync.json");
        SyncData::new(remote.to_string_lossy().to_string())
            .save(&sync_path)
            .unwrap();
        ResolvedPaths {
            data_dir: base.to_path_buf(),
            target: DbTarget::File(base.join(DB_FILE_NAME)),
            sync_path,
            legacy_config_path: base.join("local-config.json"),
        }
    }

    async fn connected(paths: &ResolvedPaths) -> DbManager {
        let manager = DbManager::new(paths.target.clone());
        manager.connect().await.unwrap();
        manager
    }

    async fn cleanup(manager: DbManager, base: PathBuf, remote: PathBuf) {
        manager.close().await.unwrap();
        let _ = fs::remove_dir_all(base);
        let _ = fs::remove_dir_all(remote);
    }

    #[tokio::test]
    async fn push_creates_snapshot_and_mirrors_assets() {
        let base = temp_dir("push");
        let remote = temp_dir("push-remote");
        let paths = build_paths(&base, &remote);
        let manager = connected(&paths).await;

        fs::write(base.join("note.txt"), b"asset").unwrap();
        // 本机 UI 偏好不应同步到云盘
        fs::write(base.join("settings.json"), b"{}").unwrap();

        let dto = push(&manager, &paths).await.unwrap();
        let name = dto.snapshot_name.clone().unwrap();
        assert_eq!(
            dto.last_status,
            Some(crate::dto::sync::SyncResultKind::Success)
        );
        assert!(remote.join(&name).exists());
        assert_eq!(fs::read(remote.join("note.txt")).unwrap(), b"asset");
        assert!(!remote.join("settings.json").exists());
        assert!(!remote.join(DB_BACKUP_FILE_NAME).exists());

        cleanup(manager, base, remote).await;
    }

    #[tokio::test]
    async fn pull_restores_latest_snapshot_and_keeps_backup() {
        let base = temp_dir("pull");
        let remote = temp_dir("pull-remote");
        let paths = build_paths(&base, &remote);
        let manager = connected(&paths).await;

        fs::write(base.join("note.txt"), b"v1").unwrap();
        push(&manager, &paths).await.unwrap();

        // 本机在推送后继续改动，拉取应恢复成云盘版本
        fs::write(base.join("note.txt"), b"v2").unwrap();

        pull(&manager, &paths).await.unwrap();

        assert_eq!(fs::read(base.join("note.txt")).unwrap(), b"v1");
        assert!(base.join(DB_BACKUP_FILE_NAME).exists());

        cleanup(manager, base, remote).await;
    }

    #[tokio::test]
    async fn pull_rejects_snapshot_from_newer_schema() {
        let base = temp_dir("schema");
        let remote = temp_dir("schema-remote");
        let paths = build_paths(&base, &remote);
        let manager = connected(&paths).await;

        fs::write(remote.join("app-20990101-0000.db"), b"fake").unwrap();
        let mut data = SyncData::new(remote.to_string_lossy().to_string());
        data.record_success(
            SyncDirection::Push,
            "app-20990101-0000.db".to_string(),
            Some(999),
        );
        data.save(&paths.sync_path).unwrap();

        let err = pull(&manager, &paths).await.unwrap_err();
        assert!(err.to_string().contains("更高版本"));
        assert!(!base.join(DB_BACKUP_FILE_NAME).exists());

        cleanup(manager, base, remote).await;
    }

    #[tokio::test]
    async fn pull_falls_back_to_legacy_db() {
        let base = temp_dir("legacy");
        let remote = temp_dir("legacy-remote");
        let paths = build_paths(&base, &remote);
        let manager = connected(&paths).await;

        push(&manager, &paths).await.unwrap();
        let snapshot_name = read_dir_names(&remote)
            .into_iter()
            .find(|name| name.starts_with("app-"))
            .unwrap();
        fs::rename(remote.join(&snapshot_name), remote.join(DB_FILE_NAME)).unwrap();

        let dto = pull(&manager, &paths).await.unwrap();
        assert_eq!(dto.snapshot_name.as_deref(), Some(DB_FILE_NAME));

        cleanup(manager, base, remote).await;
    }

    #[tokio::test]
    async fn rejects_empty_remote_dir() {
        let base = temp_dir("empty");
        let remote = base.join("remote");
        let paths = build_paths(&base, &remote);
        SyncData::new("").save(&paths.sync_path).unwrap();
        let manager = connected(&paths).await;

        let err = push(&manager, &paths).await.unwrap_err();
        assert!(err.to_string().contains("请先选择云盘同步目录"));

        cleanup(manager, base, remote).await;
    }
}
