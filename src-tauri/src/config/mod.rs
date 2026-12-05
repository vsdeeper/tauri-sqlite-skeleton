use std::path::Path;

use serde::{Deserialize, Serialize};

/// 本机配置，持久化在数据目录的 `local-config.json`。
/// 新增配置项时在此扩展字段，并保持 camelCase 以对齐前端习惯。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalConfig {
    #[serde(default)]
    pub data_dir: String,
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

    pub fn data_dir_nonempty(&self) -> Option<&str> {
        let dir = self.data_dir.trim();
        (!dir.is_empty()).then_some(dir)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_file_returns_default() {
        let config = LocalConfig::load(Path::new("definitely-missing-config.json"));
        assert!(config.data_dir.is_empty());
        assert!(config.data_dir_nonempty().is_none());
    }

    #[test]
    fn parses_camel_case_fields() {
        let json = r#"{"dataDir":"./data"}"#;
        let config: LocalConfig = serde_json::from_str(json).unwrap();
        assert_eq!(config.data_dir_nonempty(), Some("./data"));
    }
}
