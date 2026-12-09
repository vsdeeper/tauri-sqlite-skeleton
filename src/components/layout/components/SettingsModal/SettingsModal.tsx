import { Badge, Modal, Segmented, Typography } from 'antd';
import { useThemeMode } from '@/components/theme';
import type { ThemeMode } from '@/components/theme';
import { toErrorMessage } from '@/lib/api';
import { SETTINGS_MODAL_WIDTH } from '../../constants';
import { useDbStatus } from './hooks/use-db-status';
import styles from './SettingsModal.module.css';

type SettingsModalProps = {
  open: boolean;
  onClose: () => void;
};

/** 设置弹窗：主题模式切换 + 运行状态；云盘同步在工作台同步卡片内维护 */
export default function SettingsModal({ open, onClose }: SettingsModalProps) {
  return (
    <Modal
      title="设置"
      width={SETTINGS_MODAL_WIDTH}
      open={open}
      onCancel={onClose}
      footer={null}
      classNames={{ body: styles.body }}
    >
      {open ? <SettingsModalBody /> : null}
    </Modal>
  );
}

/** 弹窗内容：关闭时整体卸载，生命周期跟弹窗走 */
function SettingsModalBody() {
  const { preference, setMode } = useThemeMode();
  const status = useDbStatus(true);

  return (
    <>
      <div className={styles.inset}>
        <Typography.Text strong>外观主题</Typography.Text>
        <Typography.Paragraph type="secondary" className={styles.description}>
          选择浅色、深色或跟随系统外观
        </Typography.Paragraph>
        <Segmented
          block
          value={preference}
          onChange={(value) => setMode(value as ThemeMode)}
          options={[
            { label: '浅色', value: 'light' },
            { label: '深色', value: 'dark' },
            { label: '跟随系统', value: 'system' },
          ]}
        />
      </div>

      <div className={styles.inset}>
        <Typography.Text strong>运行状态</Typography.Text>
        <div className={styles.statusRow}>
          <span className={styles.statusLabel}>数据库</span>
          {status.isLoading ? (
            <Badge status="processing" text="检测中" />
          ) : status.isError ? (
            <Badge status="error" text={toErrorMessage(status.error)} />
          ) : (
            <Badge
              status={status.data === 'connected' ? 'success' : 'warning'}
              text={status.data === 'connected' ? '已连接' : '不可用'}
            />
          )}
        </div>
      </div>
    </>
  );
}
