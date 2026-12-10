import { applyTrayPrefs } from '@/lib/api';
import { getSetting, setSetting } from '@/lib/store/settings-store';
import { DEFAULT_TRAY_PREFS, TRAY_STORAGE_KEY, type TrayPrefs } from './constants';

/**
 * 托盘偏好外部 store（配合 useSyncExternalStore）。
 * 持久化走 settings.json；行为生效经 apply_tray_prefs 交给 Rust。
 */
let currentPrefs: TrayPrefs = { ...DEFAULT_TRAY_PREFS };
let hydrated = false;
const listeners = new Set<() => void>();

function notify(): void {
  listeners.forEach((listener) => listener());
}

function isTrayPrefs(value: unknown): value is TrayPrefs {
  if (!value || typeof value !== 'object') return false;
  const candidate = value as Record<string, unknown>;
  return typeof candidate.closeToTray === 'boolean' && typeof candidate.startInTray === 'boolean';
}

export function getTrayPrefs(): TrayPrefs {
  return currentPrefs;
}

export function getTrayHydrated(): boolean {
  return hydrated;
}

export function subscribeTrayPrefs(listener: () => void): () => void {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

/** 更新偏好：内存 → 落盘 → 通知 Rust 应用 */
export async function setTrayPrefs(next: TrayPrefs): Promise<void> {
  if (
    next.closeToTray === currentPrefs.closeToTray &&
    next.startInTray === currentPrefs.startInTray
  ) {
    return;
  }
  currentPrefs = next;
  notify();
  await setSetting(TRAY_STORAGE_KEY, next);
  // Rust 已在启动时读过盘；此处同步即时行为。非桌面环境（单测）忽略失败
  try {
    await applyTrayPrefs(next);
  } catch {
    // ignore
  }
}

/** 启动时从 settings.json 读取；桌面端再同步给 Rust（与启动读盘对齐） */
export async function hydrateTrayPrefs(): Promise<void> {
  const stored = await getSetting<unknown>(TRAY_STORAGE_KEY, DEFAULT_TRAY_PREFS);
  // 只挑已知字段：旧版本存过的 enabled 不再带回内存与 Rust
  const prefs: TrayPrefs = isTrayPrefs(stored)
    ? { closeToTray: stored.closeToTray, startInTray: stored.startInTray }
    : DEFAULT_TRAY_PREFS;
  currentPrefs = prefs;
  hydrated = true;
  notify();
  try {
    await applyTrayPrefs(prefs);
  } catch {
    // ignore
  }
}
