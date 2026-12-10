import { beforeEach, describe, expect, it, vi } from 'vitest';

const { applyTrayPrefsMock, getSettingMock, setSettingMock } = vi.hoisted(() => ({
  applyTrayPrefsMock: vi.fn<(prefs: unknown) => Promise<void>>(),
  getSettingMock: vi.fn<(key: string, fallback: unknown) => Promise<unknown>>(),
  setSettingMock: vi.fn<(key: string, value: unknown) => Promise<void>>(),
}));

vi.mock('@/lib/api', () => ({
  applyTrayPrefs: applyTrayPrefsMock,
}));

vi.mock('@/lib/store/settings-store', () => ({
  getSetting: getSettingMock,
  setSetting: setSettingMock,
  saveSettings: vi.fn(async () => undefined),
}));

import { DEFAULT_TRAY_PREFS } from './constants';
import {
  getTrayHydrated,
  getTrayPrefs,
  hydrateTrayPrefs,
  setTrayPrefs,
  subscribeTrayPrefs,
} from './store';

describe('tray store', () => {
  beforeEach(() => {
    applyTrayPrefsMock.mockReset();
    getSettingMock.mockReset();
    setSettingMock.mockReset();
    getSettingMock.mockImplementation(async (_key: string, fallback: unknown) => fallback);
    applyTrayPrefsMock.mockResolvedValue(undefined);
    setSettingMock.mockResolvedValue(undefined);
  });

  it('hydrate 读取合法偏好并同步 Rust', async () => {
    const stored = { closeToTray: false, startInTray: true };
    getSettingMock.mockResolvedValueOnce(stored);

    const listener = vi.fn();
    const unsubscribe = subscribeTrayPrefs(listener);

    await hydrateTrayPrefs();

    expect(getTrayHydrated()).toBe(true);
    expect(getTrayPrefs()).toEqual(stored);
    expect(applyTrayPrefsMock).toHaveBeenCalledWith(stored);
    expect(listener).toHaveBeenCalled();
    unsubscribe();
  });

  it('hydrate 丢弃旧版本遗留的 enabled 字段', async () => {
    getSettingMock.mockResolvedValueOnce({ enabled: false, closeToTray: true, startInTray: true });

    await hydrateTrayPrefs();

    expect(getTrayPrefs()).toEqual({ closeToTray: true, startInTray: true });
  });

  it('hydrate 遇到非法值时回退默认', async () => {
    getSettingMock.mockResolvedValueOnce({ closeToTray: 'yes' });

    await hydrateTrayPrefs();

    expect(getTrayPrefs()).toEqual(DEFAULT_TRAY_PREFS);
    expect(applyTrayPrefsMock).toHaveBeenCalledWith(DEFAULT_TRAY_PREFS);
  });

  it('setTrayPrefs 落盘并通知 Rust', async () => {
    await hydrateTrayPrefs();
    const next = { closeToTray: false, startInTray: true };

    await setTrayPrefs(next);

    expect(getTrayPrefs()).toEqual(next);
    expect(setSettingMock).toHaveBeenCalledWith('tray', next);
    expect(applyTrayPrefsMock).toHaveBeenCalledWith(next);
  });
});
