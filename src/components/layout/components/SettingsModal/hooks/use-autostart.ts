import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { App } from 'antd';
import { isAutostartEnabled, setAutostart, toErrorMessage } from '@/lib/api';

/** 缓存键集中定义，失效时只改一处 */
export const autostartQueryKey = ['autostart'] as const;

/** 开机启动开关：弹窗打开时读取系统登记状态，切换时乐观更新、失败回滚 */
export function useAutostart(open: boolean) {
  const { message } = App.useApp();
  const queryClient = useQueryClient();

  const query = useQuery({
    queryKey: autostartQueryKey,
    queryFn: () => isAutostartEnabled(),
    enabled: open,
    // 用户可能在任务管理器里改过自启项，每次打开都以系统为准
    staleTime: 0,
    retry: false,
  });

  const mutation = useMutation({
    mutationFn: (next: boolean) => setAutostart(next),
    onMutate: (next) => {
      const previous = queryClient.getQueryData<boolean>(autostartQueryKey);
      queryClient.setQueryData(autostartQueryKey, next);
      return { previous };
    },
    onError: (error, _next, context) => {
      queryClient.setQueryData(autostartQueryKey, context?.previous ?? false);
      message.error(`开机启动设置失败：${toErrorMessage(error)}`);
    },
  });

  return {
    // 非桌面环境或读取失败时按未开启展示
    enabled: query.data ?? false,
    loading: query.isFetching || mutation.isPending,
    toggle: mutation.mutate,
  };
}
