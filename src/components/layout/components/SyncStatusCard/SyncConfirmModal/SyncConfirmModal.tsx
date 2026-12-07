import { Button, Flex, Listy, Modal, Spin, Tag, Tooltip, Typography } from 'antd';
import { QuestionCircleOutlined } from '@ant-design/icons';
import dayjs from 'dayjs';
import type { SyncPreview } from '@/lib/api';
import {
  CANCEL_TEXT,
  DISABLED_NO_SOURCE,
  DISABLED_REMOTE_MISSING,
  EMPTY_TEXT,
  LATEST_TAG,
  LEGACY_FALLBACK,
  LOCAL_DB_TIME_LABEL,
  PRUNE_TAG,
  PULL_MODAL_TITLE,
  PULL_STEPS,
  PULL_TARGET_LABEL,
  PULL_TEXT,
  PULL_WARNING,
  PUSH_LOCAL_SAFE,
  PUSH_MODAL_TITLE,
  PUSH_STEPS,
  PUSH_TEXT,
  REMOTE_DIR_LABEL,
  SNAPSHOT_LIST_LABEL,
  STEPS_LABEL,
} from '../constants';
import styles from './SyncConfirmModal.module.css';

type Direction = 'push' | 'pull';

type Props = {
  open: boolean;
  direction: Direction;
  preview?: SyncPreview;
  loading: boolean;
  submitting: boolean;
  onCancel: () => void;
  onConfirm: () => void;
};

/** 同步确认弹窗：展示云盘快照实况与本次操作影响，确认后才真正执行 */
export default function SyncConfirmModal({
  open,
  direction,
  preview,
  loading,
  submitting,
  onCancel,
  onConfirm,
}: Props) {
  const isPush = direction === 'push';
  const remoteReady = preview?.remoteDirExists !== false;
  const hasPullSource = Boolean(preview?.latestSnapshot) || Boolean(preview?.legacyDbExists);
  const confirmDisabled = loading || submitting || !remoteReady || (!isPush && !hasPullSource);

  // 禁用原因：仅在需要解释的阻断态返回，加载/同步中由按钮自身反馈，不弹提示
  const disabledReason = !remoteReady
    ? DISABLED_REMOTE_MISSING
    : !isPush && !hasPullSource
      ? DISABLED_NO_SOURCE
      : null;

  return (
    <Modal
      open={open}
      title={
        <span className={styles.title}>
          {isPush ? PUSH_MODAL_TITLE : PULL_MODAL_TITLE}
          <Tooltip title={isPush ? PUSH_LOCAL_SAFE : PULL_WARNING}>
            <QuestionCircleOutlined className={styles.titleHint} />
          </Tooltip>
        </span>
      }
      mask={{ closable: !submitting }}
      onCancel={onCancel}
      footer={
        <Flex justify="end" gap={8}>
          <Button onClick={onCancel} disabled={submitting}>
            {CANCEL_TEXT}
          </Button>
          <Tooltip title={disabledReason}>
            <span className={styles.confirmWrap}>
              <Button
                type="primary"
                danger={!isPush}
                loading={submitting}
                disabled={confirmDisabled}
                onClick={onConfirm}
              >
                {isPush ? PUSH_TEXT : PULL_TEXT}
              </Button>
            </span>
          </Tooltip>
        </Flex>
      }
    >
      <div className={styles.row}>
        <span className={styles.label}>{REMOTE_DIR_LABEL}</span>
        <Typography.Text className={styles.value} ellipsis={{ tooltip: preview?.remoteDir }}>
          {preview?.remoteDir}
        </Typography.Text>
      </div>

      <div className={styles.row}>
        <span className={styles.label}>{LOCAL_DB_TIME_LABEL}</span>
        <Typography.Text className={styles.value}>
          {preview?.localDbModified
            ? dayjs(preview.localDbModified).format('YYYY-MM-DD HH:mm:ss')
            : EMPTY_TEXT}
        </Typography.Text>
      </div>

      {loading ? (
        <div className={styles.center}>
          <Spin />
        </div>
      ) : null}

      {preview && preview.remoteDirExists ? (
        <>
          <div className={styles.block}>
            <Typography.Text type="secondary" className={styles.blockTitle}>
              {STEPS_LABEL}
            </Typography.Text>
            <ol className={styles.steps}>
              {(isPush ? PUSH_STEPS : PULL_STEPS).map((step) => (
                <li key={step}>{step}</li>
              ))}
            </ol>
          </div>

          {!isPush ? (
            <div className={styles.block}>
              <Typography.Text type="secondary" className={styles.blockTitle}>
                {PULL_TARGET_LABEL}
              </Typography.Text>
              {preview.latestSnapshot ? (
                <Tag color="blue">{preview.latestSnapshot}</Tag>
              ) : (
                <Typography.Text>{LEGACY_FALLBACK}</Typography.Text>
              )}
            </div>
          ) : null}

          <div className={styles.block}>
            <Typography.Text type="secondary" className={styles.blockTitle}>
              {SNAPSHOT_LIST_LABEL}
            </Typography.Text>
            {preview.snapshots.length > 0 ? (
              <Listy
                items={[...preview.snapshots].reverse()}
                rowKey={(name) => name}
                itemRender={(name) => (
                  <div className={styles.snapshotRow}>
                    <span>{name}</span>
                    <span className={styles.tags}>
                      {name === preview.latestSnapshot ? (
                        <Tag color="blue">{LATEST_TAG}</Tag>
                      ) : null}
                      {isPush && preview.prunableSnapshots.includes(name) ? (
                        <Tag color="error">{PRUNE_TAG}</Tag>
                      ) : null}
                    </span>
                  </div>
                )}
              />
            ) : (
              <Typography.Text type="secondary">{EMPTY_TEXT}</Typography.Text>
            )}
          </div>
        </>
      ) : null}
    </Modal>
  );
}
