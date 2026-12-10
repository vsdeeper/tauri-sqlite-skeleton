import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

const { setAutostartMock, getSettingMock, setSettingMock } = vi.hoisted(() => ({
  setAutostartMock: vi.fn<(enabled: boolean) => Promise<void>>(),
  getSettingMock: vi.fn<(key: string, fallback: unknown) => Promise<unknown>>(),
  setSettingMock: vi.fn<(key: string, value: unknown) => Promise<void>>(),
}));

vi.mock('@/lib/api', () => ({ setAutostart: setAutostartMock }));

vi.mock('./settings-store', () => ({
  getSetting: getSettingMock,
  setSetting: setSettingMock,
}));

import { AUTOSTART_INITIALIZED_KEY, ensureAutostartDefault } from './autostart-default';

describe('ensureAutostartDefault', () => {
  beforeEach(() => {
    vi.stubEnv('DEV', false);
    setAutostartMock.mockReset().mockResolvedValue(undefined);
    getSettingMock.mockReset();
    setSettingMock.mockReset().mockResolvedValue(undefined);
  });

  afterEach(() => {
    vi.unstubAllEnvs();
  });

  it('首次启动时开启并写入标记', async () => {
    getSettingMock.mockResolvedValueOnce(false);

    await ensureAutostartDefault();

    expect(setAutostartMock).toHaveBeenCalledWith(true);
    expect(setSettingMock).toHaveBeenCalledWith(AUTOSTART_INITIALIZED_KEY, true);
  });

  it('已有标记时不再改动系统自启', async () => {
    getSettingMock.mockResolvedValueOnce(true);

    await ensureAutostartDefault();

    expect(setAutostartMock).not.toHaveBeenCalled();
    expect(setSettingMock).not.toHaveBeenCalled();
  });

  it('开发模式直接跳过', async () => {
    vi.stubEnv('DEV', true);

    await ensureAutostartDefault();

    expect(getSettingMock).not.toHaveBeenCalled();
    expect(setAutostartMock).not.toHaveBeenCalled();
  });

  it('开启失败时不写标记，下次启动再试', async () => {
    getSettingMock.mockResolvedValueOnce(false);
    setAutostartMock.mockRejectedValueOnce(new Error('denied'));
    const warn = vi.spyOn(console, 'warn').mockImplementation(() => undefined);

    await ensureAutostartDefault();

    expect(setSettingMock).not.toHaveBeenCalled();
    warn.mockRestore();
  });
});
