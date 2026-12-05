use tauri::State;

use crate::error::AppResult;
use crate::state::AppState;

/// 健康检查：确认 IPC 命令通道可用
#[tauri::command]
pub async fn health_check() -> AppResult<String> {
    Ok("ok".to_string())
}

/// 数据库连接状态：connected / unavailable
#[tauri::command]
pub async fn db_status(state: State<'_, AppState>) -> AppResult<String> {
    let status = if state.db.is_connected().await {
        "connected"
    } else {
        "unavailable"
    };
    Ok(status.to_string())
}
