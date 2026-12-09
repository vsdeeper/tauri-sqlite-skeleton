import { render, screen } from '@testing-library/react';
import { App } from 'antd';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { describe, expect, it, vi } from 'vitest';

vi.mock('@/components/theme', () => ({
  useThemeMode: () => ({
    mode: 'light',
    preference: 'light',
    hydrated: true,
    setMode: vi.fn(),
    toggle: vi.fn(),
  }),
}));

vi.mock('@/lib/api', async (importOriginal) => {
  const actual = await importOriginal<typeof import('@/lib/api')>();
  return { ...actual, dbStatus: vi.fn(async () => 'connected') };
});

import SettingsModal from './SettingsModal';

function renderModal() {
  const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  return render(
    <QueryClientProvider client={client}>
      <App>
        <SettingsModal open onClose={vi.fn()} />
      </App>
    </QueryClientProvider>,
  );
}

describe('SettingsModal', () => {
  it('展示主题切换与数据库连接状态', async () => {
    renderModal();

    expect(await screen.findByText('外观主题')).toBeInTheDocument();
    expect(await screen.findByText('已连接')).toBeInTheDocument();
  });
});
