import { load, type Store } from '@tauri-apps/plugin-store';

/** 本地设置文件名（存于 Tauri 应用数据目录） */
const SETTINGS_FILE = 'settings.json';

let storePromise: Promise<Store> | null = null;

/** 懒加载并复用同一个 Store 实例；autoSave 让写入后自动落盘 */
function getStore(): Promise<Store> {
  if (!storePromise) {
    storePromise = load(SETTINGS_FILE, { autoSave: true });
  }
  return storePromise;
}

/** 读取一项设置，缺失或类型不符时返回 fallback */
export async function getSetting<T>(key: string, fallback: T): Promise<T> {
  const store = await getStore();
  const value = await store.get<T>(key);
  return value === undefined || value === null ? fallback : value;
}

/** 写入一项设置（autoSave 自动持久化） */
export async function setSetting<T>(key: string, value: T): Promise<void> {
  const store = await getStore();
  await store.set(key, value);
}

/** 显式保存（autoSave 之外的兜底） */
export async function saveSettings(): Promise<void> {
  const store = await getStore();
  await store.save();
}
