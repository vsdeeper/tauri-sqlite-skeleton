import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { getSyncConfig, setSyncConfig } from '@/lib/api';

/** 缓存键集中定义，失效时只改一处 */
export const syncConfigQueryKey = ['sync-config'] as const;

/** 读取同步设置：设置弹窗打开时拉一次 */
export function useSyncConfig(enabled = true) {
  return useQuery({
    queryKey: syncConfigQueryKey,
    queryFn: getSyncConfig,
    enabled,
  });
}

/** 保存同步设置：成功后用返回值刷新缓存，表单直接回显 */
export function useSaveSyncConfig() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (remoteDataDir: string) => setSyncConfig(remoteDataDir),
    onSuccess: (data) => client.setQueryData(syncConfigQueryKey, data),
  });
}
