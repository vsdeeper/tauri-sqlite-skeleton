use std::path::Path;

use serde::{Deserialize, Serialize};

/// 首次生成配置时写入的云盘目录；之后一律以 `local-config.json` 中的值为准
pub const INITIAL_REMOTE_DATA_DIR: &str = r"D:\华为云盘";

fn initial_remote_data_dir() -> String {
    INITIAL_REMOTE_DATA_DIR.to_string()
}

/// 本机配置，持久化在数据目录的 `local-config.json`。
/// 新增配置项时在此扩展字段，并保持 camelCase 以对齐前端习惯。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalConfig {
    /// 云盘备份目录，设置页可改，同步 CLI 直接读取；空值按初始值处理
    #[serde(default = "initial_remote_data_dir")]
    pub remote_data_dir: String,
}

impl Default for LocalConfig {
    fn default() -> Self {
        Self {
            remote_data_dir: initial_remote_data_dir(),
        }
    }
}

impl LocalConfig {
    /// 读取配置；文件缺失或损坏时返回初始配置，空目录按初始值补齐，不报错
    pub fn load(path: &Path) -> Self {
        let mut config = match std::fs::read_to_string(path) {
            Ok(raw) => serde_json::from_str::<Self>(&raw).unwrap_or_default(),
            Err(_) => Self::default(),
        };
        if config.remote_data_dir.trim().is_empty() {
            config.remote_data_dir = initial_remote_data_dir();
        }
        config
    }

    /// 序列化写回磁盘；空目录落盘为初始值，父目录不存在时自动创建
    pub fn save(&self, path: &Path) -> Result<(), String> {
        let mut config = self.clone();
        if config.remote_data_dir.trim().is_empty() {
            config.remote_data_dir = initial_remote_data_dir();
        }
        let raw = serde_json::to_string_pretty(&config).map_err(|e| e.to_string())?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        std::fs::write(path, raw).map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_file_uses_initial_dir() {
        let config = LocalConfig::load(Path::new("definitely-missing-config.json"));
        assert_eq!(config.remote_data_dir, INITIAL_REMOTE_DATA_DIR);
    }

    #[test]
    fn missing_field_uses_initial_dir() {
        let config: LocalConfig = serde_json::from_str("{}").unwrap();
        assert_eq!(config.remote_data_dir, INITIAL_REMOTE_DATA_DIR);
    }

    #[test]
    fn parses_camel_case_field() {
        let json = r#"{"remoteDataDir":"D:/cloud"}"#;
        let config: LocalConfig = serde_json::from_str(json).unwrap();
        assert_eq!(config.remote_data_dir, "D:/cloud");
    }
}
