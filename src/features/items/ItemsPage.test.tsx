import { render, screen } from '@testing-library/react';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { describe, expect, it, vi } from 'vitest';

// 页面只依赖类型化 api，这里整体替换掉真实 IPC
vi.mock('@/lib/api', () => ({
  listItems: vi.fn(async () => [
    { id: '1', name: '示例条目', note: '备注', createdAt: '2026-01-01T00:00:00Z' },
  ]),
  createItem: vi.fn(),
  deleteItem: vi.fn(),
}));

import ItemsPage from './ItemsPage';

function renderPage() {
  const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  return render(
    <QueryClientProvider client={client}>
      <ItemsPage />
    </QueryClientProvider>,
  );
}

describe('ItemsPage', () => {
  it('渲染后端返回的条目列表', async () => {
    renderPage();
    expect(await screen.findByText('示例条目')).toBeInTheDocument();
    expect(screen.getByText('备注')).toBeInTheDocument();
  });
});
