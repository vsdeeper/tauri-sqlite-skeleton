import { useState } from 'react';
import Providers from '@/components/Providers';
import {
  AppLayout,
  DEFAULT_MENU_KEY,
  MENU_ITEMS,
  OverviewPage,
  PlaceholderPage,
  type MenuKey,
} from '@/components/layout';

export default function App() {
  const [activeKey, setActiveKey] = useState<MenuKey>(DEFAULT_MENU_KEY);

  return (
    <Providers>
      <AppLayout items={MENU_ITEMS} activeKey={activeKey} onSelect={setActiveKey}>
        {activeKey === 'overview' ? <OverviewPage /> : <PlaceholderPage title="示例条目" />}
      </AppLayout>
    </Providers>
  );
}
