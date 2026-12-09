import { render, screen } from '@testing-library/react';
import { App } from 'antd';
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

import SettingsModal from './SettingsModal';

function renderModal() {
  return render(
    <App>
      <SettingsModal open onClose={vi.fn()} />
    </App>,
  );
}

describe('SettingsModal', () => {
  it('展示主题切换', () => {
    renderModal();

    expect(screen.getByText('外观主题')).toBeInTheDocument();
    expect(screen.getByText('浅色')).toBeInTheDocument();
    expect(screen.getByText('深色')).toBeInTheDocument();
    expect(screen.getByText('跟随系统')).toBeInTheDocument();
  });
});
