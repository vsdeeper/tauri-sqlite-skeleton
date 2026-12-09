import type { ThemeConfig } from 'antd';

/**
 * 组件级 Token 覆盖
 * 按需取消注释并修改对应的值
 */
export const componentTokens: ThemeConfig['components'] = {
  Layout: {
    // 主内容区背景显式设回基础色，避免被 colorBgLayout 染灰
    bodyBg: 'var(--app-color-bg-base)',
    headerBg: 'transparent',
    siderBg: 'var(--app-color-bg-layout)',
    headerHeight: 56,
    headerPadding: '0 24px',
  },
  // Button: { borderRadius: 8 },
};
