import { useQuery } from '@tanstack/react-query';
import { dbStatus } from '@/lib/api';

/** 缓存键集中定义，失效时只改一处 */
export const dbStatusQueryKey = ['db-status'] as const;

/** 读取数据库连接状态；弹窗打开时才轮询，避免常驻查询 */
export function useDbStatus(enabled: boolean) {
  return useQuery({
    queryKey: dbStatusQueryKey,
    queryFn: dbStatus,
    enabled,
    refetchInterval: enabled ? 5_000 : false,
  });
}
