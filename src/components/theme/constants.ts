export type ThemeMode = 'light' | 'dark' | 'system';
export type ResolvedThemeMode = 'light' | 'dark';

export const DEFAULT_THEME_PREFERENCE: ThemeMode = 'system';
/** 三态循环顺序：light → dark → system → light */
export const THEME_MODE_CYCLE: ThemeMode[] = ['light', 'dark', 'system'];
