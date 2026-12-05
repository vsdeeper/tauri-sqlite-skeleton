use reqwest::Client;

use crate::db::manager::DbManager;
use crate::db::paths::ResolvedPaths;

/// 应用托管状态：数据库、HTTP 客户端与数据路径。
/// 后续新增的有状态资源（设备句柄、任务句柄等）都挂到这里，由 Tauri 统一管理。
pub struct AppState {
    pub db: DbManager,
    pub http: Client,
    pub resolved: ResolvedPaths,
}

impl AppState {
    pub fn new(db: DbManager, http: Client, resolved: ResolvedPaths) -> Self {
        Self { db, http, resolved }
    }
}
