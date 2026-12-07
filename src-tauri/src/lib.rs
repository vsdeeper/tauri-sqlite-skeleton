pub mod commands;
pub mod db;
pub mod dto;
pub mod error;
pub mod http;
pub mod services;
pub mod state;
pub mod sync;

use commands::health::{db_status, health_check};
use commands::items::{create_item, delete_item, list_items};
use commands::sync::{get_sync_data, set_sync_config, sync_preview, sync_pull, sync_push};
use db::manager::DbManager;
use db::paths::resolve_paths;
use reqwest::Client;
use state::AppState;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    if let Err(err) = tracing_subscriber::fmt().try_init() {
        eprintln!("日志初始化被跳过: {err}");
    }

    tauri::Builder::default()
        .plugin(tauri_plugin_store::Builder::new().build())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let base_dir = app.path().app_data_dir()?;
            let resolved = resolve_paths(&base_dir)?;
            let db = DbManager::new(resolved.target.clone());

            let http = http::client::build_http_client().unwrap_or_else(|err| {
                tracing::error!("HTTP 客户端构建失败，使用默认客户端: {err}");
                Client::new()
            });

            app.manage(AppState::new(db, http, resolved));

            // 数据库连接放后台，避免阻塞窗口首屏；失败则进入重连循环
            let handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                let state = handle.state::<AppState>();
                if let Err(err) = state.db.connect().await {
                    tracing::warn!("启动时数据库未就绪: {err}，进入后台重连");
                    state.db.reconnect_loop().await;
                }
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            health_check,
            db_status,
            list_items,
            create_item,
            delete_item,
            get_sync_data,
            set_sync_config,
            sync_push,
            sync_pull,
            sync_preview
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
