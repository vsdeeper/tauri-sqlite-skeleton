import type { TrayPrefsDto } from '@/lib/api/bindings/TrayPrefsDto';

export type TrayPrefs = TrayPrefsDto;

export const TRAY_STORAGE_KEY = 'tray';

export const DEFAULT_TRAY_PREFS: TrayPrefs = {
  closeToTray: true,
  startInTray: false,
};
