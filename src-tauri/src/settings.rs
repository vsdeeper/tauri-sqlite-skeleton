//! 本机设置 settings.json 的只读访问。写入方始终是前端（tauri-plugin-store），
//! Rust 只在启动时读取 startup 分组。

use std::fs;
use std::path::Path;

use crate::db::paths::SETTINGS_FILE_NAME;
use crate::dto::startup::StartupPrefsDto;

/// settings.json 中启动与关闭偏好的顶层键；随 cargo test 导出给前端，避免两侧手工对齐
pub const STARTUP_SETTINGS_KEY: &str = "startup";

/// 从 settings.json 读取启动与关闭偏好；文件、字段缺失或结构不合法时用默认值
pub fn load_startup_prefs(data_dir: &Path) -> StartupPrefsDto {
    let path = data_dir.join(SETTINGS_FILE_NAME);
    let Ok(raw) = fs::read_to_string(path) else {
        return StartupPrefsDto::default();
    };
    parse_startup_prefs(&raw)
}

fn parse_startup_prefs(raw: &str) -> StartupPrefsDto {
    let Ok(value) = serde_json::from_str::<serde_json::Value>(raw) else {
        return StartupPrefsDto::default();
    };
    value
        .get(STARTUP_SETTINGS_KEY)
        .and_then(|startup| serde_json::from_value::<StartupPrefsDto>(startup.clone()).ok())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_missing_startup_uses_defaults() {
        let prefs = parse_startup_prefs(r#"{"appearance":{"themeMode":"dark"}}"#);
        assert_eq!(prefs, StartupPrefsDto::default());
    }

    #[test]
    fn parse_invalid_json_uses_defaults() {
        let prefs = parse_startup_prefs("not-json");
        assert_eq!(prefs, StartupPrefsDto::default());
    }

    #[test]
    fn parse_startup_object() {
        let prefs = parse_startup_prefs(
            r#"{"startup":{"autostart":false,"closeToTray":false,"startInTray":true}}"#,
        );
        assert!(!prefs.autostart);
        assert!(!prefs.close_to_tray);
        assert!(prefs.start_in_tray);
    }

    /// 设置文件名与 Rust 会读取的分组键以 Rust 为唯一来源，随 cargo test 生成到前端 bindings
    #[test]
    fn export_settings_constants() {
        let file_name = serde_json::to_string(SETTINGS_FILE_NAME).unwrap();
        let startup_key = serde_json::to_string(STARTUP_SETTINGS_KEY).unwrap();
        let content = format!(
            "// 由 cargo test 生成，禁止手改\n\n\
             export const SETTINGS_FILE_NAME = {file_name};\n\
             export const STARTUP_SETTINGS_KEY = {startup_key};\n"
        );
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../src/lib/api/bindings/settingsConstants.ts");
        std::fs::write(path, content).unwrap();
    }
}
