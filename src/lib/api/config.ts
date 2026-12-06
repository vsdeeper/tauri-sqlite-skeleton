import type { SyncConfigDto } from './bindings/SyncConfigDto';
import { call, Command } from './ipc';

/** 对外统一命名，类型由 ts-rs 生成，避免手写与后端漂移 */
export type SyncConfig = SyncConfigDto;

export function getSyncConfig(): Promise<SyncConfig> {
  return call<SyncConfig>(Command.GetSyncConfig);
}

export function setSyncConfig(remoteDataDir: string): Promise<SyncConfig> {
  return call<SyncConfig>(Command.SetSyncConfig, { remoteDataDir });
}
