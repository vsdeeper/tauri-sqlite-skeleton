import { disable, enable, isEnabled } from '@tauri-apps/plugin-autostart';

/** 读取系统里是否已登记开机自启（以 OS 注册为准，不读本地设置） */
export function isAutostartEnabled(): Promise<boolean> {
  return isEnabled();
}

/** 登记或取消开机自启 */
export function setAutostart(enabled: boolean): Promise<void> {
  return enabled ? enable() : disable();
}
