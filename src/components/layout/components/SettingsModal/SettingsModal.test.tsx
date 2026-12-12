import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { App } from 'antd';
import { beforeEach, describe, expect, it, vi } from 'vitest';

const { setPrefsMock, setToolsMock, setHotkeysMock } = vi.hoisted(() => ({
  setPrefsMock: vi.fn(),
  setToolsMock: vi.fn().mockResolvedValue(undefined),
  setHotkeysMock: vi.fn().mockResolvedValue(undefined),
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

vi.mock('@/components/color-picker', () => ({
  useColorPickerPrefs: () => ({
    tools: { colorPicker: true },
    hotkeys: { colorPicker: 'CommandOrControl+Shift+C' },
    hydrated: true,
    setTools: setToolsMock,
    setHotkeys: setHotkeysMock,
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
    setToolsMock.mockReset().mockResolvedValue(undefined);
    setHotkeysMock.mockReset().mockResolvedValue(undefined);
  });

  it('展示外观、启动、实用工具与快捷键配置', () => {
    renderModal();

    expect(screen.getByText('外观')).toBeInTheDocument();
    expect(screen.getByText('明暗')).toBeInTheDocument();
    expect(screen.getByText('启动与关闭')).toBeInTheDocument();
    expect(screen.getByText('实用工具')).toBeInTheDocument();
    expect(screen.getByText('快捷键')).toBeInTheDocument();
    expect(screen.getAllByText('屏幕取色')).toHaveLength(2);
    expect(screen.getAllByRole('switch')).toHaveLength(4);
    expect(screen.getByDisplayValue('Ctrl+Shift+C')).toBeInTheDocument();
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

  it('关闭屏幕取色时写入 tools', async () => {
    const user = userEvent.setup();
    renderModal();

    await user.click(screen.getAllByRole('switch')[3]);
    expect(setToolsMock).toHaveBeenCalledWith({ colorPicker: false });
  });
});
