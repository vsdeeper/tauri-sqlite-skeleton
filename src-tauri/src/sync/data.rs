use std::fs;
use std::path::Path;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::error::{AppError, AppResult};

/// 首次生成配置时写入的云盘目录；之后以 `sync.json` 中的值为准
pub const INITIAL_REMOTE_DATA_DIR: &str = r"D:\华为云盘";

/// 同步方向，与界面按钮一一对应
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum SyncDirection {
    Push,
    Pull,
}

/// 同步结果
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum SyncResultKind {
    Success,
    Failed,
}

/// 同步数据：云盘目录配置 + 最近一次同步状态，持久化在数据目录的 `sync.json`
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../src/lib/api/bindings/SyncDataDto.ts")]
pub struct SyncData {
    pub remote_data_dir: String,
    #[ts(optional)]
    pub last_direction: Option<SyncDirection>,
    #[ts(optional)]
    pub last_status: Option<SyncResultKind>,
    #[ts(optional)]
    pub last_synced_at: Option<DateTime<Utc>>,
    #[ts(optional)]
    pub snapshot_name: Option<String>,
    #[ts(optional)]
    pub error_message: Option<String>,
}

/// 旧版 local-config.json 的反序列化结构，仅迁移使用
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LegacyConfig {
    remote_data_dir: String,
}

impl SyncData {
    /// 只有目录、无任何同步记录
    pub fn new(remote_data_dir: String) -> Self {
        Self {
            remote_data_dir,
            last_direction: None,
            last_status: None,
            last_synced_at: None,
            snapshot_name: None,
            error_message: None,
        }
    }

    /// 更新云盘目录，同步状态保持不变
    pub fn set_remote_dir(&mut self, remote_data_dir: String) {
        self.remote_data_dir = remote_data_dir;
    }

    /// 记录一次成功同步
    pub fn record_success(&mut self, direction: SyncDirection, snapshot_name: String) {
        self.last_direction = Some(direction);
        self.last_status = Some(SyncResultKind::Success);
        self.last_synced_at = Some(Utc::now());
        self.snapshot_name = Some(snapshot_name);
        self.error_message = None;
    }

    /// 记录一次失败同步
    pub fn record_failure(&mut self, direction: SyncDirection, error: String) {
        self.last_direction = Some(direction);
        self.last_status = Some(SyncResultKind::Failed);
        self.last_synced_at = Some(Utc::now());
        self.snapshot_name = None;
        self.error_message = Some(error);
    }

    /// 读取同步数据；`sync.json` 缺失时从旧 local-config.json 迁移目录，再缺则用初始值
    pub fn load(sync_path: &Path, legacy_path: &Path) -> Self {
        if let Ok(raw) = fs::read_to_string(sync_path) {
            if let Ok(data) = serde_json::from_str(&raw) {
                return data;
            }
        }
        let remote_data_dir = match fs::read_to_string(legacy_path) {
            Ok(raw) => serde_json::from_str::<LegacyConfig>(&raw)
                .map(|legacy| legacy.remote_data_dir)
                .unwrap_or_else(|_| INITIAL_REMOTE_DATA_DIR.to_string()),
            Err(_) => INITIAL_REMOTE_DATA_DIR.to_string(),
        };
        Self::new(remote_data_dir)
    }

    /// 写回同步数据，父目录不存在时自动创建
    pub fn save(&self, sync_path: &Path) -> AppResult<()> {
        let raw = serde_json::to_string_pretty(self).map_err(|e| AppError::Sync(e.to_string()))?;
        if let Some(parent) = sync_path.parent() {
            fs::create_dir_all(parent).map_err(|e| AppError::Sync(e.to_string()))?;
        }
        fs::write(sync_path, raw).map_err(|e| AppError::Sync(e.to_string()))
    }
}
