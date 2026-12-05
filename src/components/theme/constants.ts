export type ThemeMode = 'light' | 'dark' | 'system';
export type ResolvedThemeMode = 'light' | 'dark';

/** 持久化到 tauri-plugin-store 的键名 */
export const THEME_STORAGE_KEY = 'theme-mode';
export const DEFAULT_THEME_PREFERENCE: ThemeMode = 'system';
/** 三态循环顺序：light → dark → system → light */
export const THEME_MODE_CYCLE: ThemeMode[] = ['light', 'dark', 'system'];
