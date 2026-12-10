import { invoke } from '@tauri-apps/api/core';

/** 集中管理 IPC 命令名，组件中不再出现硬编码字符串。新增命令时在此登记 */
export const Command = {
  DbStatus: 'db_status',
  ListItems: 'list_items',
  CreateItem: 'create_item',
  DeleteItem: 'delete_item',
  GetSyncData: 'get_sync_data',
  SetSyncConfig: 'set_sync_config',
  SyncPush: 'sync_push',
  SyncPull: 'sync_pull',
  SyncPreview: 'sync_preview',
  ApplyStartupPrefs: 'apply_startup_prefs',
} as const;

/** 命令名联合类型，写错命令名在编译期就会报错 */
export type CommandName = (typeof Command)[keyof typeof Command];

/** 把 Tauri 的任意错误（字符串或 { code, message }）归一为可读文本 */
export function toErrorMessage(error: unknown): string {
  if (typeof error === 'string') return error;
  if (error instanceof Error) return error.message;
  if (error && typeof error === 'object' && 'message' in error) {
    const message = (error as { message?: unknown }).message;
    if (typeof message === 'string') return message;
  }
  return String(error);
}

/** 类型化 IPC 统一入口：所有命令经此调用，便于替换、拦截与埋点 */
export async function call<T>(command: CommandName, args?: Record<string, unknown>): Promise<T> {
  try {
    return await invoke<T>(command, args);
  } catch (error) {
    // 后端错误是 { code, message }，这里统一成 Error，界面只关心文本
    throw new Error(toErrorMessage(error));
  }
}
