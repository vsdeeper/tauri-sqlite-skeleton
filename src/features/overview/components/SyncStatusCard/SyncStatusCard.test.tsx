import { render, screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { App } from 'antd';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { beforeEach, describe, expect, it, vi } from 'vitest';

const { getSyncData, getSyncPreview, setSyncConfig, pushSync, openMock } = vi.hoisted(() => ({
  getSyncData: vi.fn(),
  getSyncPreview: vi.fn(),
  setSyncConfig: vi.fn(),
  pushSync: vi.fn(),
  openMock: vi.fn(),
}));

vi.mock('@tauri-apps/plugin-dialog', () => ({ open: openMock }));

vi.mock('@/lib/api', async (importOriginal) => {
  const actual = await importOriginal<typeof import('@/lib/api')>();
  return { ...actual, getSyncData, getSyncPreview, setSyncConfig, pushSync };
});

import SyncStatusCard from './SyncStatusCard';

const preview = {
  remoteDir: 'D:/cloud',
  remoteDirExists: true,
  localDbModified: '2026-01-01T00:00:00Z',
  snapshots: [],
  latestSnapshot: null,
  latestSnapshotModified: '2026-01-02T00:00:00Z',
  legacyDbExists: false,
  prunableSnapshots: [],
  snapshotKeep: 3,
};

function renderCard() {
  const client = new QueryClient({
    defaultOptions: { queries: { retry: false }, mutations: { retry: false } },
  });
  return render(
    <QueryClientProvider client={client}>
      <App>
        <SyncStatusCard />
      </App>
    </QueryClientProvider>,
  );
}

describe('SyncStatusCard', () => {
  beforeEach(() => {
    getSyncData.mockReset();
    getSyncPreview.mockReset();
    setSyncConfig.mockReset();
    pushSync.mockReset();
    openMock.mockReset();
  });

  it('目录为空时提示并禁用推送/拉取', async () => {
    getSyncData.mockResolvedValue({ remoteDataDir: '' });
    renderCard();

    expect(await screen.findByText('尚未选择云盘目录，选择后才能推送或拉取')).toBeInTheDocument();
    expect(screen.getByRole('button', { name: /推送到云盘/ })).toBeDisabled();
    expect(screen.getByRole('button', { name: /从云盘拉取/ })).toBeDisabled();
  });

  it('已配置目录时按钮可用', async () => {
    getSyncData.mockResolvedValue({
      remoteDataDir: 'D:/cloud',
      lastDirection: 'push',
      lastStatus: 'success',
      lastSyncedAt: '2026-01-01T00:00:00Z',
    });
    renderCard();

    expect(await screen.findByText('D:/cloud')).toBeInTheDocument();
    expect(screen.getByRole('button', { name: /推送到云盘/ })).toBeEnabled();
    expect(screen.getByRole('button', { name: /从云盘拉取/ })).toBeEnabled();
  });

  it('选择目录后保存路径', async () => {
    const user = userEvent.setup();
    getSyncData.mockResolvedValue({ remoteDataDir: '' });
    openMock.mockResolvedValue('D:/new-cloud');
    setSyncConfig.mockResolvedValue({ remoteDataDir: 'D:/new-cloud' });
    renderCard();

    await screen.findByText('尚未选择云盘目录，选择后才能推送或拉取');
    await user.click(screen.getByRole('button', { name: '选择目录' }));

    await waitFor(() => expect(setSyncConfig).toHaveBeenCalledWith('D:/new-cloud'));
  });

  it('确认后执行推送', async () => {
    const user = userEvent.setup();
    getSyncData.mockResolvedValue({ remoteDataDir: 'D:/cloud' });
    getSyncPreview.mockResolvedValue(preview);
    pushSync.mockResolvedValue({ remoteDataDir: 'D:/cloud' });
    renderCard();

    await screen.findByText('D:/cloud');
    await user.click(screen.getByRole('button', { name: /推送到云盘/ }));

    // 弹窗打开后页面上有两个「推送到云盘」按钮，点弹窗里的确认按钮
    const buttons = await screen.findAllByRole('button', { name: /推送到云盘/ });
    await user.click(buttons[buttons.length - 1]);

    await waitFor(() => expect(pushSync).toHaveBeenCalled());
  });
});
