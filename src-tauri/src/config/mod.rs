use std::path::Path;

use serde::{Deserialize, Serialize};

/// 内置默认云盘备份目录，配置缺失或为空时兜底。
pub const DEFAULT_REMOTE_DATA_DIR: &str = r"D:\Huawei\华为云盘\tauri-sqlite-skeleton";

/// 本机配置，持久化在数据目录的 `local-config.json`。
/// 新增配置项时在此扩展字段，并保持 camelCase 以对齐前端习惯。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalConfig {
    /// 云盘备份目录，同步 CLI 读取；为空时回退 [`DEFAULT_REMOTE_DATA_DIR`]
    #[serde(default)]
    pub remote_data_dir: String,
}

impl LocalConfig {
    /// 读取配置；文件缺失或损坏时返回默认空配置，不报错
    pub fn load(path: &Path) -> Self {
        match std::fs::read_to_string(path) {
            Ok(raw) => serde_json::from_str(&raw).unwrap_or_default(),
            Err(_) => Self::default(),
        }
    }

    /// 序列化写回磁盘
    pub fn save(&self, path: &Path) -> Result<(), String> {
        let raw = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        std::fs::write(path, raw).map_err(|e| e.to_string())
    }

    pub fn remote_data_dir_nonempty(&self) -> Option<&str> {
        let dir = self.remote_data_dir.trim();
        (!dir.is_empty()).then_some(dir)
    }

    /// 实际生效的云盘目录：显式配置优先，缺省回退内置默认值
    pub fn effective_remote_data_dir(&self) -> &str {
        self.remote_data_dir_nonempty()
            .unwrap_or(DEFAULT_REMOTE_DATA_DIR)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_file_falls_back_to_default() {
        let config = LocalConfig::load(Path::new("definitely-missing-config.json"));
        assert!(config.remote_data_dir.is_empty());
        assert_eq!(config.effective_remote_data_dir(), DEFAULT_REMOTE_DATA_DIR);
    }

    #[test]
    fn parses_camel_case_field() {
        let json = r#"{"remoteDataDir":"D:/cloud"}"#;
        let config: LocalConfig = serde_json::from_str(json).unwrap();
        assert_eq!(config.remote_data_dir_nonempty(), Some("D:/cloud"));
        assert_eq!(config.effective_remote_data_dir(), "D:/cloud");
    }

    #[test]
    fn blank_config_uses_default() {
        let config = LocalConfig::default();
        assert_eq!(config.effective_remote_data_dir(), DEFAULT_REMOTE_DATA_DIR);
    }
}
