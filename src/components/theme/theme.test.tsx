import { describe, expect, it, vi } from 'vitest';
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
});
