import type { ReactNode } from 'react';

/** 设置分组中的一行：左侧标签，右侧控件 */
export type SettingsRow = {
  key: string;
  label: string;
  control: ReactNode;
};
