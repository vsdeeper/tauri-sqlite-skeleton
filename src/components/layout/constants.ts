import { DashboardOutlined, UnorderedListOutlined } from '@ant-design/icons';
import type { MenuItemConfig, MenuKey } from './types';

/** 侧边栏宽度 */
export const SIDER_WIDTH = 232;

/** 设置弹窗宽度 */
export const SETTINGS_MODAL_WIDTH = 560;

/** 品牌区应用名 */
export const APP_NAME = 'Tauri SQLite 骨架';

/** 默认选中菜单 */
export const DEFAULT_MENU_KEY: MenuKey = 'overview';

/** 侧边栏菜单；页面组件映射在 App.tsx 的 PAGES，新增菜单键会被类型检查强制补齐 */
export const MENU_ITEMS: MenuItemConfig[] = [
  { key: 'overview', label: '工作台', Icon: DashboardOutlined },
  { key: 'items', label: '示例条目', Icon: UnorderedListOutlined },
];
