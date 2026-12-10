import { render, screen, waitFor } from '@testing-library/react';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import userEvent from '@testing-library/user-event';
import { App } from 'antd';
import { beforeEach, describe, expect, it, vi } from 'vitest';

const { setPrefsMock, isAutostartEnabledMock, setAutostartMock } = vi.hoisted(() => ({
  setPrefsMock: vi.fn(),
  isAutostartEnabledMock: vi.fn<() => Promise<boolean>>(),
  setAutostartMock: vi.fn<(enabled: boolean) => Promise<void>>(),
}));

vi.mock('@/components/theme', () => ({
  useThemeMode: () => ({
    mode: 'light',
    preference: 'light',
    hydrated: true,
    setMode: vi.fn(),
    toggle: vi.fn(),
  }),
}));

vi.mock('@/components/tray', () => ({
  useTrayPrefs: () => ({
    prefs: {
      closeToTray: true,
      startInTray: false,
    },
    hydrated: true,
    setPrefs: setPrefsMock,
  }),
}));

vi.mock('@/lib/api', () => ({
  isAutostartEnabled: isAutostartEnabledMock,
  setAutostart: setAutostartMock,
  toErrorMessage: (error: unknown) => String(error),
}));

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
  beforeEach(() => {
    setPrefsMock.mockReset();
    isAutostartEnabledMock.mockReset().mockResolvedValue(false);
    setAutostartMock.mockReset().mockResolvedValue(undefined);
  });

  it('展示主题与托盘配置', () => {
    renderModal();

    expect(screen.getByText('外观')).toBeInTheDocument();
    expect(screen.getByText('明暗')).toBeInTheDocument();
    expect(screen.queryByText('选择浅色、深色或跟随系统外观')).not.toBeInTheDocument();
    expect(screen.getByText('浅色')).toBeInTheDocument();
    expect(screen.getByText('深色')).toBeInTheDocument();
    expect(screen.getByText('跟随系统')).toBeInTheDocument();

    expect(screen.getByText('系统托盘')).toBeInTheDocument();
    expect(screen.getByText('开机启动')).toBeInTheDocument();
    expect(screen.getByText('关闭时最小化到托盘')).toBeInTheDocument();
    expect(screen.getByText('静默启动')).toBeInTheDocument();
    expect(screen.queryByText('启用系统托盘')).not.toBeInTheDocument();
    expect(screen.queryByText('启动时隐藏到托盘')).not.toBeInTheDocument();
    expect(screen.getAllByRole('switch')).toHaveLength(3);
  });

  it('打开时读取开机启动状态，切换时写入系统', async () => {
    const user = userEvent.setup();
    renderModal();

    const autostartSwitch = screen.getAllByRole('switch')[0];
    await waitFor(() => expect(isAutostartEnabledMock).toHaveBeenCalled());
    await waitFor(() => expect(autostartSwitch).not.toHaveClass('ant-switch-loading'));

    await user.click(autostartSwitch);
    expect(setAutostartMock).toHaveBeenCalledWith(true);
  });

  it('切换静默启动时写入偏好', async () => {
    const user = userEvent.setup();
    renderModal();

    await user.click(screen.getAllByRole('switch')[2]);
    expect(setPrefsMock).toHaveBeenCalledWith({
      closeToTray: true,
      startInTray: true,
    });
  });
});
