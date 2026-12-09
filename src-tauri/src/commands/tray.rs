use tauri::AppHandle;

use crate::dto::tray::TrayPrefsDto;
use crate::error::AppResult;
use crate::system_tray;

/// 应用系统托盘偏好（创建/销毁图标、更新关闭行为所用的内存状态）
#[tauri::command]
pub fn apply_tray_prefs(app: AppHandle, prefs: TrayPrefsDto) -> AppResult<()> {
    system_tray::apply_prefs(&app, prefs)
}
