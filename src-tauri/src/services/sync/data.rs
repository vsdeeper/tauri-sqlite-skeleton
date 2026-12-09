use std::fs;
use std::path::Path;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::dto::sync::{SyncDataDto, SyncDirection, SyncResultKind};
use crate::error::{AppError, AppResult};

/// 同步数据：云盘目录配置 + 最近一次同步状态，持久化在数据目录的 `sync.json`。
/// 与跨 IPC 的 `SyncDataDto` 分离，字段演进不影响前端契约。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncData {
    pub remote_data_dir: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_direction: Option<SyncDirection>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_status: Option<SyncResultKind>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_synced_at: Option<DateTime<Utc>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub snapshot_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error_message: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schema_version: Option<u32>,
}

/// 旧版 local-config.json 的反序列化结构，仅迁移使用
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LegacyConfig {
    remote_data_dir: String,
}

impl SyncData {
    /// 只有目录、无任何同步记录
    pub fn new(remote_data_dir: impl Into<String>) -> Self {
        Self {
            remote_data_dir: remote_data_dir.into(),
            last_direction: None,
            last_status: None,
            last_synced_at: None,
            snapshot_name: None,
            error_message: None,
            schema_version: None,
        }
    }

    /// 更新云盘目录，同步状态保持不变
    pub fn set_remote_dir(&mut self, remote_data_dir: String) {
        self.remote_data_dir = remote_data_dir;
    }

    /// 记录一次成功同步
    pub fn record_success(
        &mut self,
        direction: SyncDirection,
        snapshot_name: String,
        schema_version: Option<u32>,
    ) {
        self.last_direction = Some(direction);
        self.last_status = Some(SyncResultKind::Success);
        self.last_synced_at = Some(Utc::now());
        self.snapshot_name = Some(snapshot_name);
        self.error_message = None;
        self.schema_version = schema_version;
    }

    /// 记录一次失败同步；保留最近一次成功时的 schema 版本
    pub fn record_failure(&mut self, direction: SyncDirection, error: String) {
        self.last_direction = Some(direction);
        self.last_status = Some(SyncResultKind::Failed);
        self.last_synced_at = Some(Utc::now());
        self.snapshot_name = None;
        self.error_message = Some(error);
    }

    /// 读取同步数据；`sync.json` 缺失时从旧 local-config.json 迁移目录，再缺则用空目录
    pub fn load(sync_path: &Path, legacy_path: &Path) -> Self {
        if let Ok(raw) = fs::read_to_string(sync_path) {
            match serde_json::from_str(&raw) {
                Ok(data) => return data,
                // 解析失败时保留原文件，避免用默认值覆盖用户配置
                Err(err) => tracing::warn!("sync.json 解析失败，本次使用默认配置: {err}"),
            }
        }
        let remote_data_dir = match fs::read_to_string(legacy_path) {
            Ok(raw) => serde_json::from_str::<LegacyConfig>(&raw)
                .map(|legacy| legacy.remote_data_dir)
                .unwrap_or_default(),
            Err(_) => String::new(),
        };
        Self::new(remote_data_dir)
    }

    /// 写回同步数据：先写临时文件再 rename，避免崩溃留下半截 JSON
    pub fn save(&self, sync_path: &Path) -> AppResult<()> {
        let raw = serde_json::to_string_pretty(self).map_err(|e| AppError::Sync(e.to_string()))?;
        if let Some(parent) = sync_path.parent() {
            fs::create_dir_all(parent).map_err(|e| AppError::Sync(e.to_string()))?;
        }
        let tmp = sync_path.with_extension("json.tmp");
        fs::write(&tmp, raw).map_err(|e| AppError::Sync(e.to_string()))?;
        if let Err(err) = fs::rename(&tmp, sync_path) {
            let _ = fs::remove_file(&tmp);
            return Err(AppError::Sync(format!(
                "写入 {} 失败: {err}",
                sync_path.display()
            )));
        }
        Ok(())
    }

    /// 转为跨 IPC 的 DTO，映射集中在服务层，dto 保持叶子依赖
    pub fn to_dto(&self) -> SyncDataDto {
        SyncDataDto {
            remote_data_dir: self.remote_data_dir.clone(),
            last_direction: self.last_direction,
            last_status: self.last_status,
            last_synced_at: self.last_synced_at,
            snapshot_name: self.snapshot_name.clone(),
            error_message: self.error_message.clone(),
            schema_version: self.schema_version,
        }
    }
}
