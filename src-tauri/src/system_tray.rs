//! 系统托盘壳层接线：图标生命周期、关闭到托盘、启动显隐。

use std::fs;
use std::path::Path;
use std::sync::Mutex;

use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, Window, WindowEvent};

use crate::db::paths::SETTINGS_FILE_NAME;
use crate::dto::tray::TrayPrefsDto;
use crate::error::{AppError, AppResult};
use crate::state::AppState;

const MENU_SHOW: &str = "tray-show";
const MENU_QUIT: &str = "tray-quit";
/// 固定托盘 id，便于按 id 从资源表移除；仅 drop 本地句柄不会清掉 build 时注册的那份
const TRAY_ID: &str = "main-tray";

/// 托盘运行时状态：当前偏好 + 本地图标句柄
pub struct TrayState {
    prefs: Mutex<TrayPrefsDto>,
    icon: Mutex<Option<TrayIcon>>,
}

impl TrayState {
    pub fn new(prefs: TrayPrefsDto) -> Self {
        Self {
            prefs: Mutex::new(prefs),
            icon: Mutex::new(None),
        }
    }

    pub fn prefs(&self) -> TrayPrefsDto {
        *self
            .prefs
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

/// 从 settings.json 读取 tray 偏好；文件或字段缺失时用默认值
pub fn load_prefs(data_dir: &Path) -> TrayPrefsDto {
    let path = data_dir.join(SETTINGS_FILE_NAME);
    let Ok(raw) = fs::read_to_string(path) else {
        return TrayPrefsDto::default();
    };
    parse_prefs_json(&raw)
}

fn parse_prefs_json(raw: &str) -> TrayPrefsDto {
    let Ok(value) = serde_json::from_str::<serde_json::Value>(raw) else {
        return TrayPrefsDto::default();
    };
    value
        .get("tray")
        .and_then(|tray| serde_json::from_value::<TrayPrefsDto>(tray.clone()).ok())
        .unwrap_or_default()
}

/// 启动时挂载状态、按需建托盘，并决定是否显示主窗口
pub fn init(app: &AppHandle, prefs: TrayPrefsDto) -> AppResult<()> {
    // 先取出判定用字段，再 manage（避免分析器把后续 prefs 当成已 move）
    let tray_enabled = prefs.enabled;
    let start_in_tray = prefs.start_in_tray;
    app.manage(TrayState::new(prefs));
    // 菜单事件挂一次即可；若挂在每次 build 上会向全局 listener 列表累加
    app.on_menu_event(|app, event| match event.id() {
        id if *id == MENU_SHOW => show_main_window(app),
        id if *id == MENU_QUIT => quit_app(app),
        _ => {}
    });
    if tray_enabled {
        ensure_tray(app)?;
    }
    // visible:false 启动；仅在「启用且启动隐藏」时保持隐藏
    let should_show = matches!((tray_enabled, start_in_tray), (false, _) | (true, false));
    if should_show {
        show_main_window(app);
    }
    Ok(())
}

/// 应用新偏好：更新内存、创建或销毁托盘；关闭托盘时先拉起主窗口
pub fn apply_prefs(app: &AppHandle, prefs: TrayPrefsDto) -> AppResult<()> {
    let state = app.state::<TrayState>();
    {
        let mut guard = state
            .prefs
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        *guard = prefs;
    }

    if prefs.enabled {
        ensure_tray(app)?;
    } else {
        show_main_window(app);
        destroy_tray(app);
    }
    Ok(())
}

/// 关闭请求：启用且关闭到托盘时拦截并隐藏，否则走默认关闭
pub fn handle_window_event(window: &Window, event: &WindowEvent) {
    let WindowEvent::CloseRequested { api, .. } = event else {
        return;
    };
    let Some(state) = window.try_state::<TrayState>() else {
        return;
    };
    let prefs = state.prefs();
    if prefs.enabled && prefs.close_to_tray {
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

/// 同时清本地句柄与资源表条目，避免 OS 托盘图标残留后再次创建变成双图标
fn destroy_tray(app: &AppHandle) {
    let state = app.state::<TrayState>();
    {
        let mut icon = state
            .icon
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        *icon = None;
    }
    let _ = app.remove_tray_by_id(TRAY_ID);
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
    fn parse_missing_tray_uses_defaults() {
        let prefs = parse_prefs_json(r#"{"theme-mode":"dark"}"#);
        assert_eq!(prefs, TrayPrefsDto::default());
    }

    #[test]
    fn parse_invalid_json_uses_defaults() {
        let prefs = parse_prefs_json("not-json");
        assert_eq!(prefs, TrayPrefsDto::default());
    }

    #[test]
    fn parse_tray_object() {
        let prefs = parse_prefs_json(
            r#"{"tray":{"enabled":false,"closeToTray":false,"startInTray":true}}"#,
        );
        assert!(!prefs.enabled);
        assert!(!prefs.close_to_tray);
        assert!(prefs.start_in_tray);
    }
}
