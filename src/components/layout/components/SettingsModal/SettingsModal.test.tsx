import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { App } from 'antd';
import { describe, expect, it, vi } from 'vitest';

const setPrefsMock = vi.fn();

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
      enabled: true,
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
  it('展示主题与托盘配置', () => {
    renderModal();

    expect(screen.getByText('外观')).toBeInTheDocument();
    expect(screen.getByText('明暗')).toBeInTheDocument();
    expect(screen.queryByText('选择浅色、深色或跟随系统外观')).not.toBeInTheDocument();
    expect(screen.queryByText('控制托盘图标与窗口关闭、启动时的行为')).not.toBeInTheDocument();
    expect(screen.getByText('浅色')).toBeInTheDocument();
    expect(screen.getByText('深色')).toBeInTheDocument();
    expect(screen.getByText('跟随系统')).toBeInTheDocument();

    expect(screen.getByText('系统托盘')).toBeInTheDocument();
    expect(screen.getByText('启用系统托盘')).toBeInTheDocument();
    expect(screen.getByText('关闭窗口时最小化到托盘')).toBeInTheDocument();
    expect(screen.getByText('启动时隐藏到托盘')).toBeInTheDocument();
  });

  it('切换启用托盘时写入偏好', async () => {
    const user = userEvent.setup();
    renderModal();

    const switches = screen.getAllByRole('switch');
    // 三项：启用 / 关闭到托盘 / 启动隐藏
    expect(switches).toHaveLength(3);

    await user.click(switches[0]);
    expect(setPrefsMock).toHaveBeenCalledWith({
      enabled: false,
      closeToTray: true,
      startInTray: false,
    });
  });
});
