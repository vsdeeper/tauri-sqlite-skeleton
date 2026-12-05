import { call, Command } from './ipc';

export type DbStatus = 'connected' | 'unavailable';

/** IPC 通道健康检查 */
export function healthCheck(): Promise<string> {
  return call<string>(Command.HealthCheck);
}

/** 数据库连接状态 */
export function dbStatus(): Promise<DbStatus> {
  return call<DbStatus>(Command.DbStatus);
}
