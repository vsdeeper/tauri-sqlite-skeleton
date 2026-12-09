import { theme, type ThemeConfig } from 'antd';
import { darkSeedTokens, seedTokens } from './tokens';
import { componentTokens } from './components';

/**
 * 浅色主题：直接传给 ConfigProvider 的 theme 属性。
 * cssVar.prefix 设为 'app'，antd 设计 token 以 --app-* 注入 :root
 */
export const appTheme: ThemeConfig = {
  token: seedTokens,
  components: componentTokens,
  cssVar: { prefix: 'app' },
};

/** 暗色主题：与浅色共用同一 cssVar.prefix，切换 algorithm 后整体自动换肤 */
export const darkTheme: ThemeConfig = {
  ...appTheme,
  algorithm: theme.darkAlgorithm,
  token: darkSeedTokens,
};
