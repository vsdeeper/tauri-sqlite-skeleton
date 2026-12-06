import {
  BgColorsOutlined,
  CalendarOutlined,
  DashboardOutlined,
  DatabaseOutlined,
  FolderOutlined,
  HddOutlined,
  ThunderboltOutlined,
  UnorderedListOutlined,
} from '@ant-design/icons';
import type { FeatureCardItem, MenuItemConfig, MenuKey, StatItem } from './types';

/** 侧边栏宽度 */
export const SIDER_WIDTH = 232;

/** 设置弹窗宽度 */
export const SETTINGS_MODAL_WIDTH = 480;

/** 品牌区应用名 */
export const APP_NAME = 'Tauri SQLite 骨架';

/** 默认选中菜单 */
export const DEFAULT_MENU_KEY: MenuKey = 'overview';

/** 侧边栏菜单 */
export const MENU_ITEMS: MenuItemConfig[] = [
  { key: 'overview', label: '工作台', Icon: DashboardOutlined },
  { key: 'items', label: '示例条目', Icon: UnorderedListOutlined },
];

/** 工作台特性卡片 */
export const FEATURE_CARDS: FeatureCardItem[] = [
  {
    key: 'rust',
    title: 'Rust 后端',
    description: '分层清晰，经 IPC 与前端通信',
    Icon: ThunderboltOutlined,
  },
  {
    key: 'sqlite',
    title: 'SQLite 存储',
    description: '嵌入式 WAL 模式，零外部服务',
    Icon: DatabaseOutlined,
  },
  {
    key: 'theme',
    title: '主题切换',
    description: '支持浅色、深色与跟随系统',
    Icon: BgColorsOutlined,
  },
];

/** 统计数据 */
export const STATS_ITEMS: StatItem[] = [
  { key: 'count', label: '条目总数', value: '128', Icon: FolderOutlined },
  { key: 'storage', label: '存储占用', value: '2.4 MB', Icon: HddOutlined },
  { key: 'days', label: '运行天数', value: '365 天', Icon: CalendarOutlined },
];

/** 工作台欢迎语 */
export const WELCOME_TEXT =
  '欢迎使用 Tauri SQLite 骨架，这是一个基于 Tauri 与 Rust 构建的桌面应用骨架。';

/** 统计区标题 */
export const STATS_TITLE = '统计数据';

/** 横幅文案 */
export const BANNER_TITLE = '探索更多可能';
export const BANNER_TEXT = '了解架构约定与数据同步机制，快速搭建属于你的桌面应用。';
export const BANNER_BUTTON_TEXT = '开始使用';
