import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { useState } from 'react';
import { App } from 'antd';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { describe, expect, it, vi } from 'vitest';

// 设置弹窗依赖主题 Context，这里替换为静态桩
vi.mock('@/components/theme', () => ({
  useThemeMode: () => ({
    mode: 'light',
    preference: 'light',
    hydrated: true,
    setMode: vi.fn(),
    toggle: vi.fn(),
  }),
}));

// 设置弹窗会查询数据库状态，避免测试环境真的走 IPC
vi.mock('@/lib/api', async (importOriginal) => {
  const actual = await importOriginal<typeof import('@/lib/api')>();
  return { ...actual, dbStatus: vi.fn(async () => 'connected') };
});

import AppLayout from './AppLayout';
import { DEFAULT_MENU_KEY, MENU_ITEMS } from './constants';
import type { MenuKey } from './types';

function renderLayout() {
  const client = new QueryClient({
    defaultOptions: { queries: { retry: false }, mutations: { retry: false } },
  });

  function Harness() {
    const [activeKey, setActiveKey] = useState<MenuKey>(DEFAULT_MENU_KEY);
    return (
      <QueryClientProvider client={client}>
        <App>
          <AppLayout items={MENU_ITEMS} activeKey={activeKey} onSelect={setActiveKey}>
            {activeKey === 'overview' ? <div>工作台内容</div> : <div>条目内容</div>}
          </AppLayout>
        </App>
      </QueryClientProvider>
    );
  }
  return render(<Harness />);
}

describe('AppLayout', () => {
  it('渲染品牌、菜单、当前页标题与设置入口', () => {
    renderLayout();
    expect(screen.getByText('Tauri SQLite 骨架')).toBeInTheDocument();
    expect(screen.getByRole('menu')).toHaveTextContent('工作台');
    expect(screen.getByRole('banner')).toHaveTextContent('工作台');
    expect(screen.getByText('设置')).toBeInTheDocument();
  });

  it('点击菜单切换页头标题与主内容区', async () => {
    const user = userEvent.setup();
    renderLayout();
    expect(screen.getByRole('heading', { level: 4, name: '工作台' })).toBeInTheDocument();
    expect(screen.getByText('工作台内容')).toBeInTheDocument();
    await user.click(screen.getByText('示例条目'));
    expect(await screen.findByText('条目内容')).toBeInTheDocument();
    expect(screen.getByRole('heading', { level: 4, name: '示例条目' })).toBeInTheDocument();
  });

  it('点击设置入口打开弹窗', async () => {
    const user = userEvent.setup();
    renderLayout();
    await user.click(screen.getByRole('button', { name: /设置/ }));
    expect(await screen.findByText('外观主题')).toBeInTheDocument();
  });
});
