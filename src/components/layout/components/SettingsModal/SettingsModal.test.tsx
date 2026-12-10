import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { App } from 'antd';
import { beforeEach, describe, expect, it, vi } from 'vitest';

const { setPrefsMock } = vi.hoisted(() => ({ setPrefsMock: vi.fn() }));

vi.mock('@/components/theme', () => ({
  useThemeMode: () => ({
    mode: 'light',
    preference: 'light',
    hydrated: true,
    setMode: vi.fn(),
    toggle: vi.fn(),
  }),
}));

vi.mock('@/components/startup', () => ({
  useStartupPrefs: () => ({
    prefs: {
      autostart: true,
      closeToTray: true,
      startInTray: false,
    },
    hydrated: true,
    setPrefs: setPrefsMock,
  }),
}));

import SettingsModal from './SettingsModal';

function renderModal() {
  return render(
    <App>
      <SettingsModal open onClose={vi.fn()} />
    </App>,
  );
}

describe('SettingsModal', () => {
  beforeEach(() => {
    setPrefsMock.mockReset();
  });

  it('展示外观与启动关闭配置', () => {
    renderModal();

    expect(screen.getByText('外观')).toBeInTheDocument();
    expect(screen.getByText('明暗')).toBeInTheDocument();
    expect(screen.getByText('浅色')).toBeInTheDocument();
    expect(screen.getByText('深色')).toBeInTheDocument();
    expect(screen.getByText('跟随系统')).toBeInTheDocument();

    expect(screen.getByText('启动与关闭')).toBeInTheDocument();
    expect(screen.queryByText('系统托盘')).not.toBeInTheDocument();
    expect(screen.getByText('开机启动')).toBeInTheDocument();
    expect(screen.getByText('关闭时最小化到托盘')).toBeInTheDocument();
    expect(screen.getByText('静默启动')).toBeInTheDocument();
    expect(screen.getAllByRole('switch')).toHaveLength(3);
  });

  it('切换开机启动时写入偏好', async () => {
    const user = userEvent.setup();
    renderModal();

    await user.click(screen.getAllByRole('switch')[0]);
    expect(setPrefsMock).toHaveBeenCalledWith({
      autostart: false,
      closeToTray: true,
      startInTray: false,
    });
  });

  it('切换静默启动时写入偏好', async () => {
    const user = userEvent.setup();
    renderModal();

    await user.click(screen.getAllByRole('switch')[2]);
    expect(setPrefsMock).toHaveBeenCalledWith({
      autostart: true,
      closeToTray: true,
      startInTray: true,
    });
  });
});
