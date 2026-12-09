import type { TrayPrefsDto } from './bindings/TrayPrefsDto';
import { call, Command } from './ipc';

/** 对外统一命名，类型由 ts-rs 生成 */
export type TrayPrefs = TrayPrefsDto;

/** 将托盘偏好应用到 Rust（创建/销毁图标、更新关闭行为） */
export function applyTrayPrefs(prefs: TrayPrefs): Promise<void> {
  return call<void>(Command.ApplyTrayPrefs, { prefs });
}
