import { invoke } from '@tauri-apps/api/core';

/** 集中管理 IPC 命令名，组件中不再出现硬编码字符串。新增命令时在此登记 */
export const Command = {
  HealthCheck: 'health_check',
  DbStatus: 'db_status',
  ListItems: 'list_items',
  CreateItem: 'create_item',
  DeleteItem: 'delete_item',
  GetSyncData: 'get_sync_data',
  SetSyncConfig: 'set_sync_config',
  SyncPush: 'sync_push',
  SyncPull: 'sync_pull',
  SyncPreview: 'sync_preview',
} as const;

/** 类型化 IPC 统一入口：所有命令经此调用，便于替换、拦截与埋点 */
export async function call<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  return invoke<T>(command, args);
}
