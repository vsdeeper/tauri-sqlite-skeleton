import { Modal, Segmented, Typography } from 'antd';
import { useThemeMode } from '@/components/theme';
import type { ThemeMode } from '@/components/theme';
import { SETTINGS_MODAL_WIDTH } from '../../constants';
import styles from './SettingsModal.module.css';

type SettingsModalProps = {
  open: boolean;
  onClose: () => void;
};

/** 设置弹窗：主题模式切换，内容超长时 body 内部滚动 */
export default function SettingsModal({ open, onClose }: SettingsModalProps) {
  const { preference, setMode } = useThemeMode();

  return (
    <Modal
      title="设置"
      width={SETTINGS_MODAL_WIDTH}
      open={open}
      onCancel={onClose}
      footer={null}
      classNames={{ body: styles.body }}
    >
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
    </Modal>
  );
}
