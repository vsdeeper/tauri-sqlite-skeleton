import { describe, expect, it, vi } from 'vitest';
import { setWindowTheme } from '@/lib/api/window';
import { getSetting, patchSetting } from '@/lib/store/settings-store';
import {
  getHydrated,
  getResolvedMode,
  getThemePreference,
  hydrateThemeMode,
  setThemeMode,
  subscribeThemeMode,
  toggleThemeMode,
} from './store';
import { applyThemeToDom, resolveMode } from './utils';

describe('theme utils', () => {
  it('resolveMode 只在 system 时读系统偏好', () => {
    expect(resolveMode('light')).toBe('light');
    expect(resolveMode('dark')).toBe('dark');
    // setup-dom 的 matchMedia 桩固定 matches=false
    expect(resolveMode('system')).toBe('light');
  });

  it('applyThemeToDom 同步 data-theme 与 color-scheme', () => {
    applyThemeToDom('dark');
    expect(document.documentElement.dataset.theme).toBe('dark');
    expect(document.documentElement.style.colorScheme).toBe('dark');
  });
});

describe('theme store', () => {
  it('hydrate 后按偏好生效，set/toggle 会通知订阅者', async () => {
    const listener = vi.fn();
    const unsubscribe = subscribeThemeMode(listener);

    await hydrateThemeMode();
    expect(getHydrated()).toBe(true);
    expect(getThemePreference()).toBe('system');
    expect(getResolvedMode()).toBe('light');

    setThemeMode('dark');
    expect(getThemePreference()).toBe('dark');
    expect(getResolvedMode()).toBe('dark');
    expect(document.documentElement.dataset.theme).toBe('dark');

    toggleThemeMode();
    expect(getThemePreference()).toBe('system');
    expect(listener).toHaveBeenCalled();

    unsubscribe();
    listener.mockClear();
    setThemeMode('light');
    expect(listener).not.toHaveBeenCalled();
  });

  it('偏好读写 settings.json 的 appearance.themeMode', async () => {
    vi.mocked(getSetting).mockResolvedValueOnce({ themeMode: 'dark' });

    await hydrateThemeMode();
    expect(getSetting).toHaveBeenLastCalledWith('appearance', null);
    expect(getThemePreference()).toBe('dark');

    setThemeMode('light');
    expect(patchSetting).toHaveBeenLastCalledWith('appearance', { themeMode: 'light' });
  });

  it('appearance 缺失或值非法时回退 system', async () => {
    vi.mocked(getSetting).mockResolvedValueOnce({ themeMode: 'blue' });

    await hydrateThemeMode();
    expect(getThemePreference()).toBe('system');
  });

  it('系统标题栏随偏好同步，system 交给 Tauri 跟随系统', async () => {
    vi.mocked(getSetting).mockResolvedValueOnce({ themeMode: 'dark' });
    await hydrateThemeMode();
    expect(setWindowTheme).toHaveBeenLastCalledWith('dark');

    setThemeMode('light');
    expect(setWindowTheme).toHaveBeenLastCalledWith('light');

    setThemeMode('system');
    expect(setWindowTheme).toHaveBeenLastCalledWith(null);
  });
});
