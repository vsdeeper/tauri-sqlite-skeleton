import type { ThemeConfig } from 'antd';

/**
 * 全局主题 Token（种子 + 别名级别）
 * 改这里即可影响整个应用的视觉风格
 *
 * @see https://ant.design/docs/react/customize-theme-cn#token
 */
export const seedTokens = {
  // ===== 品牌色 =====
  colorPrimary: '#1677ff',

  // ===== 语义色 =====
  colorSuccess: '#52c41a',
  colorWarning: '#faad14',
  colorError: '#ff4d4f',
  colorInfo: '#1677ff',

  // ===== 背景 / 前景（生成 --app-color-bg-base / --app-color-text-base 等）=====
  colorBgBase: '#ffffff',
  colorTextBase: '#141414',
  colorBgLayout: '#f9fafb',

  // ===== 圆角 =====
  borderRadius: 6,

  // ===== 字号 / 字体 =====
  fontSize: 14,
  fontFamily:
    "-apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, 'Helvetica Neue', Arial, 'Noto Sans', sans-serif",

  // ===== 控件尺寸 =====
  controlHeight: 32,
  sizeUnit: 4,
  sizeStep: 4,

  // ===== 动效 =====
  motion: true,
} satisfies ThemeConfig['token'];

/**
 * 暗色种子 Token
 * 仅覆盖极性反转的背景/前景种子色，其余复用 light，别名 token 由 darkAlgorithm 派生
 */
export const darkSeedTokens = {
  ...seedTokens,
  colorBgBase: '#141414',
  colorTextBase: '#ffffff',
  colorBgLayout: '#0d0d0d',
} satisfies ThemeConfig['token'];
