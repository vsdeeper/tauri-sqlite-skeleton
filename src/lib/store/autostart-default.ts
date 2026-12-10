import { setAutostart } from '@/lib/api';
import { getSetting, setSetting } from './settings-store';

/** 标记首次默认开启已执行过，之后完全听用户的开关 */
export const AUTOSTART_INITIALIZED_KEY = 'autostartInitialized';

/**
 * 首次启动时默认开启开机自启。
 * 开发模式跳过，避免把 dev 构建的 exe 路径写进系统自启项；失败只告警不阻塞启动。
 */
export async function ensureAutostartDefault(): Promise<void> {
  if (import.meta.env.DEV) return;
  try {
    const initialized = await getSetting(AUTOSTART_INITIALIZED_KEY, false);
    if (initialized) return;
    await setAutostart(true);
    await setSetting(AUTOSTART_INITIALIZED_KEY, true);
  } catch (error) {
    console.warn('默认开启开机自启失败', error);
  }
}
