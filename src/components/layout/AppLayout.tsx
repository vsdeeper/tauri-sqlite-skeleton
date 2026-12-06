import { useState, type ReactNode } from 'react';
import { Layout } from 'antd';
import AppBrand from './components/AppBrand';
import AppMenu from './components/AppMenu';
import SettingsModal from './components/SettingsModal';
import SettingsEntry from './components/SettingsEntry';
import { SIDER_WIDTH } from './constants';
import type { MenuItemConfig, MenuKey } from './types';
import styles from './AppLayout.module.css';

export type AppLayoutProps = {
  items: MenuItemConfig[];
  activeKey: MenuKey;
  onSelect: (key: MenuKey) => void;
  children: ReactNode;
};

/** 应用外壳：固定侧边栏 + 主内容区，设置弹窗为内部闭环 */
export default function AppLayout({ items, activeKey, onSelect, children }: AppLayoutProps) {
  const [settingsOpen, setSettingsOpen] = useState(false);

  return (
    <Layout className={styles.layout}>
      <Layout.Sider width={SIDER_WIDTH} trigger={null} className={styles.sider}>
        <AppBrand />
        <AppMenu items={items} activeKey={activeKey} onSelect={onSelect} />
        <div className={styles.settings}>
          <SettingsEntry onClick={() => setSettingsOpen(true)} />
        </div>
        <SettingsModal open={settingsOpen} onClose={() => setSettingsOpen(false)} />
      </Layout.Sider>
      <Layout.Content className={styles.content}>{children}</Layout.Content>
    </Layout>
  );
}
