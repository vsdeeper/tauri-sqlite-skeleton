import { beforeEach, describe, expect, it, vi } from 'vitest';

const { invokeMock } = vi.hoisted(() => ({ invokeMock: vi.fn() }));

vi.mock('@tauri-apps/api/core', () => ({
  invoke: (...args: unknown[]) => invokeMock(...args),
}));

import { dbStatus } from './health';
import { createItem, deleteItem, listItems } from './items';
import { getSyncData, getSyncPreview, pullSync, pushSync, setSyncConfig } from './sync';
import { applyColorPickerPrefs, startColorPick } from './color-picker';
import { applyStartupPrefs } from './startup';
import { setTitleBarColor } from './window';

describe('类型化 api 封装', () => {
  beforeEach(() => {
    invokeMock.mockReset();
  });

  it('items 调用对应命令与参数', async () => {
    invokeMock.mockResolvedValue([]);
    await listItems();
    expect(invokeMock).toHaveBeenLastCalledWith('list_items', undefined);

    invokeMock.mockResolvedValue({ id: '1' });
    await createItem({ name: 'n', note: 'x' });
    expect(invokeMock).toHaveBeenLastCalledWith('create_item', { input: { name: 'n', note: 'x' } });

    invokeMock.mockResolvedValue(1);
    await deleteItem('1');
    expect(invokeMock).toHaveBeenLastCalledWith('delete_item', { id: '1' });
  });

  it('sync 调用对应命令与参数', async () => {
    invokeMock.mockResolvedValue({ remoteDataDir: '' });
    await getSyncData();
    expect(invokeMock).toHaveBeenLastCalledWith('get_sync_data', undefined);

    await setSyncConfig('D:/cloud');
    expect(invokeMock).toHaveBeenLastCalledWith('set_sync_config', { remoteDataDir: 'D:/cloud' });

    await pushSync();
    expect(invokeMock).toHaveBeenLastCalledWith('sync_push', undefined);

    await pullSync();
    expect(invokeMock).toHaveBeenLastCalledWith('sync_pull', undefined);

    await getSyncPreview();
    expect(invokeMock).toHaveBeenLastCalledWith('sync_preview', undefined);
  });

  it('health 返回数据库状态', async () => {
    invokeMock.mockResolvedValue('connected');
    await expect(dbStatus()).resolves.toBe('connected');
    expect(invokeMock).toHaveBeenLastCalledWith('db_status', undefined);
  });

  it('startup 调用对应命令与参数', async () => {
    invokeMock.mockResolvedValue(undefined);
    const prefs = { autostart: false, closeToTray: false, startInTray: true };
    await applyStartupPrefs(prefs);
    expect(invokeMock).toHaveBeenLastCalledWith('apply_startup_prefs', { prefs });
  });

  it('color-picker 调用对应命令与参数', async () => {
    invokeMock.mockResolvedValue(undefined);
    const prefs = { enabled: true, hotkey: 'CommandOrControl+Shift+C' };
    await applyColorPickerPrefs(prefs);
    expect(invokeMock).toHaveBeenLastCalledWith('apply_color_picker_prefs', { prefs });

    await startColorPick();
    expect(invokeMock).toHaveBeenLastCalledWith('start_color_pick', undefined);
  });

  it('window 下发标题栏配色，失败时静默', async () => {
    const colors = { caption: '#0d0d0d', text: '#ffffff' };
    invokeMock.mockResolvedValue(undefined);
    await setTitleBarColor(colors);
    expect(invokeMock).toHaveBeenLastCalledWith('set_title_bar_color', colors);

    invokeMock.mockRejectedValue('not in tauri');
    await expect(setTitleBarColor(colors)).resolves.toBeUndefined();
  });
});
