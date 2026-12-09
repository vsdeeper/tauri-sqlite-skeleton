import { useSyncExternalStore } from 'react';
import { getTrayHydrated, getTrayPrefs, setTrayPrefs, subscribeTrayPrefs } from './store';

/** 订阅托盘偏好外部 store */
export function useTrayPrefs() {
  const prefs = useSyncExternalStore(subscribeTrayPrefs, getTrayPrefs, getTrayPrefs);
  const hydrated = useSyncExternalStore(subscribeTrayPrefs, getTrayHydrated, getTrayHydrated);
  return { prefs, hydrated, setPrefs: setTrayPrefs };
}
