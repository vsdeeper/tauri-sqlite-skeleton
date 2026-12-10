//! 系统托盘壳层接线：图标生命周期、关闭到托盘、启动显隐。

use std::fs;
use std::path::Path;
use std::sync::Mutex;

use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, Window, WindowEvent};

use crate::db::paths::SETTINGS_FILE_NAME;
use crate::dto::startup::StartupPrefsDto;
use crate::error::{AppError, AppResult};
use crate::state::AppState;

const MENU_SHOW: &str = "tray-show";
const MENU_QUIT: &str = "tray-quit";
/// 固定托盘 id，按 id 查资源表判重，避免重复创建出双图标
const TRAY_ID: &str = "main-tray";
/// settings.json 中启动与关闭偏好的顶层键，需与前端 SETTINGS_KEYS.startup 一致
const STARTUP_SETTINGS_KEY: &str = "startup";

/// 托盘运行时状态：当前偏好 + 本地图标句柄
pub struct TrayState {
    prefs: Mutex<StartupPrefsDto>,
    icon: Mutex<Option<TrayIcon>>,
}

impl TrayState {
    pub fn new(prefs: StartupPrefsDto) -> Self {
        Self {
            prefs: Mutex::new(prefs),
            icon: Mutex::new(None),
        }
    }

    pub fn prefs(&self) -> StartupPrefsDto {
        *self
            .prefs
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

/// 从 settings.json 读取启动与关闭偏好；文件或字段缺失时用默认值
pub fn load_prefs(data_dir: &Path) -> StartupPrefsDto {
    let path = data_dir.join(SETTINGS_FILE_NAME);
    let Ok(raw) = fs::read_to_string(path) else {
        return StartupPrefsDto::default();
    };
    parse_prefs_json(&raw)
}

fn parse_prefs_json(raw: &str) -> StartupPrefsDto {
    let Ok(value) = serde_json::from_str::<serde_json::Value>(raw) else {
        return StartupPrefsDto::default();
    };
    value
        .get(STARTUP_SETTINGS_KEY)
        .and_then(|startup| serde_json::from_value::<StartupPrefsDto>(startup.clone()).ok())
        .unwrap_or_default()
}

/// 启动时挂载状态、建托盘，并决定是否显示主窗口
pub fn init(app: &AppHandle, prefs: StartupPrefsDto) -> AppResult<()> {
    let start_in_tray = prefs.start_in_tray;
    app.manage(TrayState::new(prefs));
    // 菜单事件挂一次即可；若挂在每次 build 上会向全局 listener 列表累加
    app.on_menu_event(|app, event| match event.id() {
        id if *id == MENU_SHOW => show_main_window(app),
        id if *id == MENU_QUIT => quit_app(app),
        _ => {}
    });
    ensure_tray(app)?;
    // visible:false 启动；静默启动时保持隐藏，只留托盘入口
    if !start_in_tray {
        show_main_window(app);
    }
    Ok(())
}

/// 应用新偏好：只更新内存，关闭行为与下次启动显隐据此判断
pub fn apply_prefs(app: &AppHandle, prefs: StartupPrefsDto) -> AppResult<()> {
    let state = app.state::<TrayState>();
    let mut guard = state
        .prefs
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    *guard = prefs;
    Ok(())
}

/// 关闭请求：开启关闭到托盘时拦截并隐藏，否则走默认关闭
pub fn handle_window_event(window: &Window, event: &WindowEvent) {
    let WindowEvent::CloseRequested { api, .. } = event else {
        return;
    };
    let Some(state) = window.try_state::<TrayState>() else {
        return;
    };
    let prefs = state.prefs();
    if prefs.close_to_tray {
        api.prevent_close();
        let _ = window.hide();
    }
}

pub fn show_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

fn ensure_tray(app: &AppHandle) -> AppResult<()> {
    let state = app.state::<TrayState>();
    let mut icon = state
        .icon
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if icon.is_some() || app.tray_by_id(TRAY_ID).is_some() {
        return Ok(());
    }
    *icon = Some(build_tray(app)?);
    Ok(())
}

fn build_tray(app: &AppHandle) -> AppResult<TrayIcon> {
    let show_item = MenuItem::with_id(app, MENU_SHOW, "显示主窗口", true, None::<&str>)
        .map_err(|err| AppError::Config(err.to_string()))?;
    let quit_item = MenuItem::with_id(app, MENU_QUIT, "退出", true, None::<&str>)
        .map_err(|err| AppError::Config(err.to_string()))?;
    let menu = Menu::with_items(app, &[&show_item, &quit_item])
        .map_err(|err| AppError::Config(err.to_string()))?;

    let mut builder = TrayIconBuilder::with_id(TRAY_ID)
        .menu(&menu)
        .show_menu_on_left_click(false)
        .tooltip("Tauri SQLite 骨架")
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_main_window(tray.app_handle());
            }
        });

    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }

    builder
        .build(app)
        .map_err(|err| AppError::Config(err.to_string()))
}

/// 退出前等待同步闸门，避免 pull 换库中途被掐断
fn quit_app(app: &AppHandle) {
    let handle = app.clone();
    tauri::async_runtime::spawn(async move {
        if let Some(state) = handle.try_state::<AppState>() {
            let _guard = state.sync_guard.lock().await;
        }
        handle.exit(0);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_missing_startup_uses_defaults() {
        let prefs = parse_prefs_json(r#"{"appearance":{"themeMode":"dark"}}"#);
        assert_eq!(prefs, StartupPrefsDto::default());
    }

    #[test]
    fn parse_invalid_json_uses_defaults() {
        let prefs = parse_prefs_json("not-json");
        assert_eq!(prefs, StartupPrefsDto::default());
    }

    #[test]
    fn parse_startup_object() {
        let prefs = parse_prefs_json(
            r#"{"startup":{"autostart":false,"closeToTray":false,"startInTray":true}}"#,
        );
        assert!(!prefs.autostart);
        assert!(!prefs.close_to_tray);
        assert!(prefs.start_in_tray);
    }
}
