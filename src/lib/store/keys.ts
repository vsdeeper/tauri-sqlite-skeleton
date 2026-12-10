/**
 * settings.json 顶层键，与设置弹窗分组一一对应。
 * startup 需与 Rust system_tray 的 STARTUP_SETTINGS_KEY 一致。
 */
export const SETTINGS_KEYS = {
  appearance: 'appearance',
  startup: 'startup',
} as const;
