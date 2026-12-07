use std::fs;
use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use serde::Serialize;
use ts_rs::TS;

use crate::db::paths::{ResolvedPaths, DB_FILE_NAME};
use crate::error::AppResult;

use super::data::SyncData;
use super::snapshot;

/// 同步确认弹窗的预览数据：云盘实况 + 本次操作影响，只读不写任何文件
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../src/lib/api/bindings/SyncPreviewDto.ts")]
pub struct SyncPreviewDto {
    pub remote_dir: String,
    pub remote_dir_exists: bool,
    /// 本地库最后修改时间，取主库与 WAL 文件修改时间的较大值
    #[ts(optional)]
    pub local_db_modified: Option<DateTime<Utc>>,
    /// 云盘快照，按时间升序（旧 → 新）
    pub snapshots: Vec<String>,
    /// 云盘最新快照，拉取时将使用它
    pub latest_snapshot: Option<String>,
    /// 云盘 legacy `app.db` 是否存在，无快照时拉取回退用
    pub legacy_db_exists: bool,
    /// 推送后预计被清理的旧快照（推送会新增一份，故按保留份数减一推算）
    pub prunable_snapshots: Vec<String>,
    pub snapshot_keep: usize,
}

/// 读取云盘同步预览：目录缺失时不报错，用标志位返回，由弹窗提示并禁用确认
pub fn preview(paths: &ResolvedPaths) -> AppResult<SyncPreviewDto> {
    let data = SyncData::load(&paths.sync_path, &paths.legacy_config_path);
    let remote_dir = PathBuf::from(data.remote_data_dir.trim());
    let remote_dir_exists = remote_dir.is_dir();
    let local_db_modified = paths.target.file_path().and_then(local_db_modified);

    let mut snapshots = Vec::new();
    let mut latest_snapshot = None;
    let mut legacy_db_exists = false;
    let mut prunable_snapshots = Vec::new();

    if remote_dir_exists {
        let names = super::engine::read_dir_names(&remote_dir);

        snapshots = names
            .iter()
            .filter(|name| snapshot::snapshot_sort_key(name).is_some())
            .cloned()
            .collect();
        snapshots.sort_by(|a, b| {
            let key_a = snapshot::snapshot_sort_key(a).expect("已过滤为合法快照");
            let key_b = snapshot::snapshot_sort_key(b).expect("已过滤为合法快照");
            key_a.cmp(&key_b)
        });

        latest_snapshot = snapshot::pick_latest(&names);
        // symlink_metadata 不 follow reparse point，避免云盘占位符触发网络访问
        legacy_db_exists = remote_dir
            .join(DB_FILE_NAME)
            .symlink_metadata()
            .map(|meta| meta.is_file())
            .unwrap_or(false);
        prunable_snapshots = snapshot::prunable(&names, snapshot::SNAPSHOT_KEEP - 1);
    }

    Ok(SyncPreviewDto {
        remote_dir: data.remote_data_dir,
        remote_dir_exists,
        local_db_modified,
        snapshots,
        latest_snapshot,
        legacy_db_exists,
        prunable_snapshots,
        snapshot_keep: snapshot::SNAPSHOT_KEEP,
    })
}

/// 读取本地库最后修改时间：取主库与 WAL 的较大值，
/// 覆盖数据仍停留在 WAL、主库未 checkpoint 时主库时间偏旧的情况
fn local_db_modified(local_db: &Path) -> Option<DateTime<Utc>> {
    let wal = PathBuf::from(format!("{}-wal", local_db.to_string_lossy()));
    [local_db, wal.as_path()]
        .iter()
        .filter_map(|path| fs::metadata(path).ok()?.modified().ok())
        .map(DateTime::<Utc>::from)
        .max()
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use super::*;
    use crate::db::paths::DbTarget;

    fn temp_dir(tag: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("sync-preview-test-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// 写一份指向 remote 的 sync.json，并构造路径集合
    fn build(base: &Path, remote: &Path) -> ResolvedPaths {
        let sync_path = base.join("sync.json");
        SyncData::new(remote.to_string_lossy().to_string())
            .save(&sync_path)
            .unwrap();
        ResolvedPaths {
            data_dir: base.to_path_buf(),
            target: DbTarget::File(base.join("app.db")),
            sync_path,
            legacy_config_path: base.join("local-config.json"),
        }
    }

    #[test]
    fn reports_local_db_modified_time() {
        let base = temp_dir("local-time");
        let remote = base.join("remote");
        std::fs::create_dir_all(&remote).unwrap();
        let local_db = base.join(DB_FILE_NAME);
        std::fs::write(&local_db, b"x").unwrap();

        let dto = preview(&build(&base, &remote)).unwrap();

        let expected =
            DateTime::<Utc>::from(std::fs::metadata(&local_db).unwrap().modified().unwrap());
        assert_eq!(dto.local_db_modified, Some(expected));

        std::fs::remove_dir_all(&base).unwrap();
    }

    #[test]
    fn takes_newer_of_db_and_wal_modified() {
        let base = temp_dir("wal-time");
        let remote = base.join("remote");
        std::fs::create_dir_all(&remote).unwrap();
        let local_db = base.join(DB_FILE_NAME);
        std::fs::write(&local_db, b"x").unwrap();
        let wal = PathBuf::from(format!("{}-wal", local_db.to_string_lossy()));
        std::fs::write(&wal, b"w").unwrap();

        let dto = preview(&build(&base, &remote)).unwrap();

        let expected = [&local_db, &wal]
            .iter()
            .filter_map(|path| std::fs::metadata(path).unwrap().modified().ok())
            .map(DateTime::<Utc>::from)
            .max()
            .unwrap();
        assert_eq!(dto.local_db_modified, Some(expected));

        std::fs::remove_dir_all(&base).unwrap();
    }

    #[test]
    fn lists_snapshots_sorted_and_picks_latest() {
        let base = temp_dir("sorted");
        let remote = base.join("remote");
        std::fs::create_dir_all(&remote).unwrap();
        for name in [
            "app-20261203-1000.db",
            "app-20261201-1000.db",
            "app-20261205-1000.db",
        ] {
            std::fs::write(remote.join(name), b"x").unwrap();
        }

        let dto = preview(&build(&base, &remote)).unwrap();

        assert!(dto.remote_dir_exists);
        assert_eq!(
            dto.snapshots,
            vec![
                "app-20261201-1000.db".to_string(),
                "app-20261203-1000.db".to_string(),
                "app-20261205-1000.db".to_string(),
            ]
        );
        assert_eq!(
            dto.latest_snapshot,
            Some("app-20261205-1000.db".to_string())
        );
        assert_eq!(dto.snapshot_keep, 3);

        std::fs::remove_dir_all(&base).unwrap();
    }

    #[test]
    fn predicts_prunable_after_push() {
        let base = temp_dir("prune");
        let remote = base.join("remote");
        std::fs::create_dir_all(&remote).unwrap();
        for name in [
            "app-20261201-1000.db",
            "app-20261202-1000.db",
            "app-20261203-1000.db",
        ] {
            std::fs::write(remote.join(name), b"x").unwrap();
        }

        let dto = preview(&build(&base, &remote)).unwrap();

        // 当前 3 份，推送后变 4 份只留 3，最旧 1 份将被清理
        assert_eq!(
            dto.prunable_snapshots,
            vec!["app-20261201-1000.db".to_string()]
        );

        std::fs::remove_dir_all(&base).unwrap();
    }

    #[test]
    fn detects_legacy_db_without_snapshot() {
        let base = temp_dir("legacy");
        let remote = base.join("remote");
        std::fs::create_dir_all(&remote).unwrap();
        std::fs::write(remote.join(DB_FILE_NAME), b"x").unwrap();

        let dto = preview(&build(&base, &remote)).unwrap();

        assert!(dto.legacy_db_exists);
        assert_eq!(dto.latest_snapshot, None);

        std::fs::remove_dir_all(&base).unwrap();
    }

    #[test]
    fn handles_missing_remote_dir() {
        let base = temp_dir("missing");
        let remote = base.join("not-exist");

        let dto = preview(&build(&base, &remote)).unwrap();

        assert!(!dto.remote_dir_exists);
        assert!(dto.snapshots.is_empty());
        assert_eq!(dto.latest_snapshot, None);
        assert!(dto.prunable_snapshots.is_empty());

        std::fs::remove_dir_all(&base).unwrap();
    }
}
