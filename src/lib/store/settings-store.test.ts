import { beforeEach, describe, expect, it, vi } from 'vitest';

const { loadMock, store } = vi.hoisted(() => {
  const store = {
    get: vi.fn(),
    set: vi.fn(),
    save: vi.fn(),
  };
  return { loadMock: vi.fn(async () => store), store };
});

vi.mock('@tauri-apps/plugin-store', () => ({ load: loadMock }));

import { getSetting, saveSettings, setSetting } from './settings-store';

describe('settings-store', () => {
  beforeEach(() => {
    store.get.mockReset();
    store.set.mockReset();
    store.save.mockReset();
  });

  it('缺失值返回 fallback，存在时返回原值，且只加载一次 Store', async () => {
    store.get.mockResolvedValueOnce(undefined).mockResolvedValueOnce('dark');

    await expect(getSetting('theme-mode', 'system')).resolves.toBe('system');
    await expect(getSetting('theme-mode', 'system')).resolves.toBe('dark');

    // 懒加载单例：多次读取只 load 一次
    expect(loadMock).toHaveBeenCalledTimes(1);
    expect(loadMock).toHaveBeenCalledWith('settings.json', { autoSave: true });
  });

  it('写入与显式保存都走同一个 Store', async () => {
    await setSetting('theme-mode', 'dark');
    await saveSettings();

    expect(store.set).toHaveBeenCalledWith('theme-mode', 'dark');
    expect(store.save).toHaveBeenCalled();
  });
});
