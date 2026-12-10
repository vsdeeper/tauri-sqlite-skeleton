import { hydrateStartupPrefs } from '@/components/startup';
import { hydrateThemeMode } from '@/components/theme';

let pending: Promise<void> | null = null;

/**
 * 启动时统一读取本机设置（主题、启动偏好）。
 * StrictMode 下 effect 会执行两次，这里复用同一个 Promise，保证只读盘、只下发 Rust 一次。
 */
export function hydrateSettings(): Promise<void> {
  pending ??= Promise.all([hydrateThemeMode(), hydrateStartupPrefs()]).then(() => undefined);
  return pending;
}
