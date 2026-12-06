import { App, Badge, Button, Card, Popconfirm, Tag, Tooltip, Typography } from 'antd';
import { CloudDownloadOutlined, CloudUploadOutlined } from '@ant-design/icons';
import { open } from '@tauri-apps/plugin-dialog';
import dayjs from 'dayjs';
import 'dayjs/locale/zh-cn';
import relativeTime from 'dayjs/plugin/relativeTime';
import { usePullSync, usePushSync, useSaveSyncConfig, useSyncData } from '@/features/sync';
import {
  CANCEL_TEXT,
  CARD_TITLE,
  DIRECTION_TEXT,
  DIR_UPDATED,
  EMPTY_TEXT,
  LAST_SYNC_LABEL,
  PICK_DIR_TEXT,
  PICK_DIR_UNSUPPORTED,
  PULL_CONFIRM,
  PULL_TEXT,
  PUSH_CONFIRM,
  PUSH_TEXT,
  REMOTE_DIR_LABEL,
  SNAPSHOT_LABEL,
} from './constants';
import styles from './SyncStatusCard.module.css';

dayjs.extend(relativeTime);
dayjs.locale('zh-cn');

/** 工作台数据同步卡片：云盘目录配置 + 最近同步状态 + 推送/拉取，卡片内闭环 */
export default function SyncStatusCard() {
  const { message } = App.useApp();
  const syncData = useSyncData();
  const saveConfig = useSaveSyncConfig();
  const push = usePushSync();
  const pull = usePullSync();

  const data = syncData.data;
  const hasLastSync = Boolean(data?.lastDirection && data?.lastStatus);

  // 目录只能通过系统选择框挑选，选完立即落盘
  const handlePickDirectory = async () => {
    try {
      const picked = await open({
        directory: true,
        multiple: false,
        defaultPath: data?.remoteDataDir || undefined,
      });
      if (typeof picked !== 'string') return;
      saveConfig.mutate(picked, {
        onSuccess: () => message.success(DIR_UPDATED),
        onError: (error) => message.error(String(error)),
      });
    } catch {
      message.error(PICK_DIR_UNSUPPORTED);
    }
  };

  const notifyError = (error: unknown) => message.error(String(error));

  return (
    <section className={styles.section}>
      <Card loading={syncData.isLoading}>
        <div className={styles.header}>
          <Typography.Text strong>{CARD_TITLE}</Typography.Text>
          {push.isPending || pull.isPending ? <Badge status="processing" text="同步中" /> : null}
        </div>

        <div className={styles.row}>
          <span className={styles.label}>{REMOTE_DIR_LABEL}</span>
          <Tooltip title={data?.remoteDataDir}>
            <span className={styles.value}>{data?.remoteDataDir}</span>
          </Tooltip>
          <Button type="link" size="small" onClick={handlePickDirectory}>
            {PICK_DIR_TEXT}
          </Button>
        </div>

        <div className={styles.row}>
          <span className={styles.label}>{LAST_SYNC_LABEL}</span>
          {hasLastSync ? (
            <span className={styles.syncInfo}>
              <Tag>{DIRECTION_TEXT[data!.lastDirection!]}</Tag>
              <Badge
                status={data!.lastStatus === 'success' ? 'success' : 'error'}
                text={data!.lastStatus === 'success' ? '成功' : '失败'}
              />
              {data!.lastSyncedAt ? (
                <span className={styles.time}>{dayjs(data!.lastSyncedAt).fromNow()}</span>
              ) : null}
            </span>
          ) : (
            <Typography.Text type="secondary">{EMPTY_TEXT}</Typography.Text>
          )}
        </div>

        {data?.snapshotName ? (
          <div className={styles.row}>
            <span className={styles.label}>{SNAPSHOT_LABEL}</span>
            <span className={styles.value}>{data.snapshotName}</span>
          </div>
        ) : null}

        {data?.errorMessage ? (
          <Typography.Paragraph type="danger" className={styles.error}>
            {data.errorMessage}
          </Typography.Paragraph>
        ) : null}

        <div className={styles.actions}>
          <Popconfirm
            title={PUSH_CONFIRM}
            okText={PUSH_TEXT}
            cancelText={CANCEL_TEXT}
            onConfirm={() => push.mutate(undefined, { onError: notifyError })}
          >
            <Button
              type="primary"
              icon={<CloudUploadOutlined />}
              loading={push.isPending}
              disabled={pull.isPending}
            >
              {PUSH_TEXT}
            </Button>
          </Popconfirm>

          <Popconfirm
            title={PULL_CONFIRM}
            okText={PULL_TEXT}
            cancelText={CANCEL_TEXT}
            okButtonProps={{ danger: true }}
            onConfirm={() => pull.mutate(undefined, { onError: notifyError })}
          >
            <Button
              type="primary"
              danger
              icon={<CloudDownloadOutlined />}
              loading={pull.isPending}
              disabled={push.isPending}
            >
              {PULL_TEXT}
            </Button>
          </Popconfirm>
        </div>
      </Card>
    </section>
  );
}
