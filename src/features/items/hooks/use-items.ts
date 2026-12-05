import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { createItem, listItems, type NewItem } from '@/lib/api';

/** 缓存键集中定义，失效时只改一处 */
export const itemsQueryKey = ['items'] as const;

/** 读取列表：组件只关心 data / isLoading / isError */
export function useItems() {
  return useQuery({
    queryKey: itemsQueryKey,
    queryFn: listItems,
  });
}

/** 新增条目：成功后让列表缓存失效，自动重新拉取 */
export function useCreateItem() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (input: NewItem) => createItem(input),
    onSuccess: () => client.invalidateQueries({ queryKey: itemsQueryKey }),
  });
}
