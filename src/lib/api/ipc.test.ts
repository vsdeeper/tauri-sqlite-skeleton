import { beforeEach, describe, expect, it, vi } from 'vitest';

const { invokeMock } = vi.hoisted(() => ({ invokeMock: vi.fn() }));

vi.mock('@tauri-apps/api/core', () => ({
  invoke: (...args: unknown[]) => invokeMock(...args),
}));

import { call, Command } from './ipc';

describe('ipc', () => {
  beforeEach(() => {
    invokeMock.mockReset();
  });

  it('转发命令名与参数', async () => {
    invokeMock.mockResolvedValueOnce('ok');
    await expect(call<string>(Command.HealthCheck)).resolves.toBe('ok');
    expect(invokeMock).toHaveBeenCalledWith('health_check', undefined);
  });

  it('命令名登记表与后端保持一致', () => {
    expect(Command.ListItems).toBe('list_items');
    expect(Command.CreateItem).toBe('create_item');
    expect(Command.DeleteItem).toBe('delete_item');
  });
});
