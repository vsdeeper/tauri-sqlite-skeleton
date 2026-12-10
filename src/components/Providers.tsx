import { useEffect, useState } from 'react';
import { QueryClientProvider } from '@tanstack/react-query';
import { hydrateStartupPrefs } from '@/components/startup';
import { ThemeProvider, ThemedConfigProvider } from '@/components/theme';
import { createQueryClient } from '@/lib/query/query-client';

/** 全局 Provider 装配：主题状态 → antd 主题/locale → 数据层 */
export default function Providers({ children }: { children: React.ReactNode }) {
  const [queryClient] = useState(createQueryClient);

  useEffect(() => {
    void hydrateStartupPrefs();
  }, []);

  return (
    <ThemeProvider>
      <ThemedConfigProvider>
        <QueryClientProvider client={queryClient}>{children}</QueryClientProvider>
      </ThemedConfigProvider>
    </ThemeProvider>
  );
}
