import { Flex, Modal, Segmented, Switch } from 'antd';
import { useThemeMode } from '@/components/theme';
import { useTrayPrefs } from '@/components/tray';
import type { TrayPrefs } from '@/components/tray';
import { SETTINGS_MODAL_WIDTH } from '../../constants';
import SettingsSection from './components/SettingsSection';
import { THEME_OPTIONS } from './constants';
import { useAutostart } from './hooks/use-autostart';
import type { SettingsRow } from './types';
import styles from './SettingsModal.module.css';

type SettingsModalProps = {
  open: boolean;
  onClose: () => void;
};

/** 设置弹窗：主题与系统托盘；云盘同步在工作台同步卡片内维护 */
export default function SettingsModal({ open, onClose }: SettingsModalProps) {
  const { preference, setMode } = useThemeMode();
  const { prefs, setPrefs } = useTrayPrefs();
  const autostart = useAutostart(open);

  const patchTray = (patch: Partial<TrayPrefs>) => {
    void setPrefs({ ...prefs, ...patch });
  };

  const appearanceRows: SettingsRow[] = [
    {
      key: 'theme',
      label: '明暗',
      control: <Segmented value={preference} onChange={setMode} options={THEME_OPTIONS} />,
    },
  ];

  const trayRows: SettingsRow[] = [
    {
      key: 'autostart',
      label: '开机启动',
      control: (
        <Switch
          checked={autostart.enabled}
          loading={autostart.loading}
          onChange={(checked) => autostart.toggle(checked)}
        />
      ),
    },
    {
      key: 'closeToTray',
      label: '关闭时最小化到托盘',
      control: (
        <Switch
          checked={prefs.closeToTray}
          onChange={(closeToTray) => patchTray({ closeToTray })}
        />
      ),
    },
    {
      key: 'startInTray',
      label: '静默启动',
      control: (
        <Switch
          checked={prefs.startInTray}
          onChange={(startInTray) => patchTray({ startInTray })}
        />
      ),
    },
  ];

  return (
    <Modal title="设置" width={SETTINGS_MODAL_WIDTH} open={open} onCancel={onClose} footer={null}>
      {/* 上下内边距写在自有层：antd bodyPadding:0 会压过 classNames.body 的 padding */}
      <Flex vertical gap={24} className={styles.content}>
        <SettingsSection title="外观" rows={appearanceRows} />
        <SettingsSection title="系统托盘" rows={trayRows} />
      </Flex>
    </Modal>
  );
}
