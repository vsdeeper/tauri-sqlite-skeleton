import { render, screen } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';
import type { SyncPreview } from '@/lib/api';
import SyncConfirmModal from './SyncConfirmModal';

const preview: SyncPreview = {
  remoteDir: 'D:/cloud',
  remoteDirExists: true,
  localDbModified: '2026-01-01T00:00:00Z',
  snapshots: ['app-20260102-1000.db'],
  latestSnapshot: 'app-20260102-1000.db',
  latestSnapshotModified: '2026-01-02T00:00:00Z',
  legacyDbExists: false,
  prunableSnapshots: [],
  snapshotKeep: 3,
};

function renderModal(direction: 'push' | 'pull') {
  return render(
    <SyncConfirmModal
      open
      direction={direction}
      preview={preview}
      loading={false}
      submitting={false}
      onCancel={vi.fn()}
      onConfirm={vi.fn()}
    />,
  );
}

describe('SyncConfirmModal', () => {
  it('云盘比本机新时，推送给出提示', async () => {
    renderModal('push');
    expect(
      await screen.findByText('云盘快照比本机新，推送前请确认不需要先拉取'),
    ).toBeInTheDocument();
  });

  it('云盘比本机新时，拉取不告警', async () => {
    renderModal('pull');
    expect(
      screen.queryByText('云盘快照比本机新，推送前请确认不需要先拉取'),
    ).not.toBeInTheDocument();
  });

  it('显示云盘快照更新时间', async () => {
    renderModal('pull');
    expect(await screen.findByText('云盘更新时间')).toBeInTheDocument();
  });
});
