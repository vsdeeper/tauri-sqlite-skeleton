import { SNAPSHOT_KEEP } from '@/constants/generated/syncConstants';

/** 卡片与字段文案 */
export const CARD_TITLE = '数据同步';
export const REMOTE_DIR_LABEL = '云盘目录';
export const LAST_SYNC_LABEL = '最近同步';
export const SNAPSHOT_LABEL = '库文件快照';
export const PICK_DIR_TEXT = '选择目录';
export const PICK_DIR_UNSUPPORTED = '当前环境不支持目录选择';
export const DIR_UPDATED = '同步地址已更新';
export const EMPTY_TEXT = '尚未同步';
export const NOT_CONFIGURED_TEXT = '未设置';
export const NO_REMOTE_DIR_HINT = '尚未选择云盘目录，选择后才能推送或拉取';
export const CANCEL_TEXT = '取消';

/** 操作按钮文案 */
export const PUSH_TEXT = '推送到云盘';
export const PULL_TEXT = '从云盘拉取';

/** 弹窗标题 */
export const PUSH_MODAL_TITLE = '推送到云盘';
export const PULL_MODAL_TITLE = '从云盘拉取';

/** 弹窗字段标签 */
export const LOCAL_DB_TIME_LABEL = '本地更新时间';
export const REMOTE_SNAPSHOT_TIME_LABEL = '云盘更新时间';
export const STEPS_LABEL = '将执行';
export const SNAPSHOT_LIST_LABEL = '库文件快照';
export const PULL_TARGET_LABEL = '将恢复的快照';
export const LATEST_TAG = '最新';
export const PRUNE_TAG = '将清理';

/** 推送步骤 */
export const PUSH_STEPS = [
  '生成本机数据库的一致快照',
  '镜像非受管文件到云盘',
  `新增一份数据库快照，云盘仅保留最近 ${SNAPSHOT_KEEP} 份`,
] as const;

/** 拉取步骤 */
export const PULL_STEPS = [
  '下载云盘最新快照并校验完整性与版本，不通过则本机不动',
  '备份本机数据库，并关闭连接释放文件占用',
  '镜像云盘非受管文件到本机',
  '用云盘最新快照替换本机数据库',
] as const;

/** 提示与警告 */
export const PUSH_LOCAL_SAFE = '本地数据不会被改动';
export const PULL_WARNING = '本机数据库将被覆盖，本机多余的非受管文件会被删除，此操作不可撤销';
export const PUSH_REMOTE_NEWER_HINT = '云盘快照比本机新，推送前请确认不需要先拉取';
export const PULL_LOCAL_NEWER_HINT = '本机数据比云盘快照新，拉取会覆盖本机较新的数据';

/** 确认按钮被禁用时的悬浮原因 */
export const DISABLED_REMOTE_MISSING = '云盘目录在本地不可用，请确认云盘已联网同步，或重新选择目录';
export const DISABLED_NO_SOURCE = '云盘上没有可拉取的快照';

/** 方向标签文案，键与后端枚举一致 */
export const DIRECTION_TEXT = { push: '推送', pull: '拉取' } as const;
