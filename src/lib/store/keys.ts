import { STARTUP_SETTINGS_KEY } from '@/constants/generated/settingsConstants';

/**
 * settings.json 顶层键，与设置弹窗分组一一对应。
 * startup 会被 Rust 启动时读取，键名由 cargo test 从 Rust 生成。
 */
export const SETTINGS_KEYS = {
  appearance: 'appearance',
  startup: STARTUP_SETTINGS_KEY,
} as const;
