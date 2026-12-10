use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// 系统托盘本机偏好；由 ts-rs 生成前端类型，与 settings.json 的 tray 字段对齐
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../src/lib/api/bindings/TrayPrefsDto.ts")]
pub struct TrayPrefsDto {
    pub close_to_tray: bool,
    pub start_in_tray: bool,
}

impl Default for TrayPrefsDto {
    fn default() -> Self {
        Self {
            close_to_tray: true,
            start_in_tray: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_prefs_match_product_defaults() {
        let prefs = TrayPrefsDto::default();
        assert!(prefs.close_to_tray);
        assert!(!prefs.start_in_tray);
    }

    #[test]
    fn roundtrip_camel_case_json() {
        // 旧版本写入的 enabled 字段需被忽略
        let raw = r#"{"enabled":false,"closeToTray":true,"startInTray":true}"#;
        let prefs: TrayPrefsDto = serde_json::from_str(raw).unwrap();
        assert!(prefs.close_to_tray);
        assert!(prefs.start_in_tray);
        let value = serde_json::to_value(prefs).unwrap();
        assert_eq!(value["closeToTray"], true);
        assert_eq!(value["startInTray"], true);
        assert!(value.get("enabled").is_none());
    }
}
