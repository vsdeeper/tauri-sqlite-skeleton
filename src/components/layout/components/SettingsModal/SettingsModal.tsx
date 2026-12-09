import { Divider, Flex, Modal, Segmented, Switch, Typography } from 'antd';
import { useThemeMode } from '@/components/theme';
import type { ThemeMode } from '@/components/theme';
import { useTrayPrefs } from '@/components/tray';
import type { TrayPrefs } from '@/components/tray';
import { SETTINGS_MODAL_WIDTH } from '../../constants';
import styles from './SettingsModal.module.css';

type SettingsModalProps = {
  open: boolean;
  onClose: () => void;
};

/** 设置弹窗：主题与系统托盘；云盘同步在工作台同步卡片内维护 */
export default function SettingsModal({ open, onClose }: SettingsModalProps) {
  const { preference, setMode } = useThemeMode();
  const { prefs, setPrefs } = useTrayPrefs();

  const patchTray = (patch: Partial<TrayPrefs>) => {
    void setPrefs({ ...prefs, ...patch });
  };

  return (
    <Modal title="设置" width={SETTINGS_MODAL_WIDTH} open={open} onCancel={onClose} footer={null}>
      {/* 上下内边距写在自有层：antd bodyPadding:0 会压过 classNames.body 的 padding */}
      <div className={styles.content}>
        <Flex vertical gap={0}>
          <Flex vertical gap={0}>
            <Typography.Title level={5} className={styles.sectionTitle}>
              外观主题
            </Typography.Title>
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
          </Flex>

          <Divider className={styles.sectionDivider} />

          <Flex vertical gap={12}>
            <div>
              <Typography.Title level={5} className={styles.sectionTitle}>
                系统托盘
              </Typography.Title>
              <Typography.Paragraph type="secondary" className={styles.description}>
                控制托盘图标与窗口关闭、启动时的行为
              </Typography.Paragraph>
            </div>
            <Flex align="center" justify="space-between" gap={8}>
              <Typography.Text>启用系统托盘</Typography.Text>
              <Switch checked={prefs.enabled} onChange={(enabled) => patchTray({ enabled })} />
            </Flex>
            <Flex align="center" justify="space-between" gap={8}>
              <Typography.Text type={prefs.enabled ? undefined : 'secondary'}>
                关闭窗口时最小化到托盘
              </Typography.Text>
              <Switch
                checked={prefs.closeToTray}
                disabled={!prefs.enabled}
                onChange={(closeToTray) => patchTray({ closeToTray })}
              />
            </Flex>
            <Flex align="center" justify="space-between" gap={8}>
              <Typography.Text type={prefs.enabled ? undefined : 'secondary'}>
                启动时隐藏到托盘
              </Typography.Text>
              <Switch
                checked={prefs.startInTray}
                disabled={!prefs.enabled}
                onChange={(startInTray) => patchTray({ startInTray })}
              />
            </Flex>
          </Flex>
        </Flex>
      </div>
    </Modal>
  );
}
