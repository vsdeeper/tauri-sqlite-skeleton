import { Flex, Modal, Segmented, Switch } from 'antd';
import { useStartupPrefs } from '@/components/startup';
import type { StartupPrefs } from '@/components/startup';
import { useThemeMode } from '@/components/theme';
import { SETTINGS_MODAL_WIDTH } from '../../constants';
import SettingsSection from './components/SettingsSection';
import { THEME_OPTIONS } from './constants';
import type { SettingsRow } from './types';
import styles from './SettingsModal.module.css';

type SettingsModalProps = {
  open: boolean;
  onClose: () => void;
};

/** 设置弹窗：外观与启动关闭行为；云盘同步在工作台同步卡片内维护 */
export default function SettingsModal({ open, onClose }: SettingsModalProps) {
  const { preference, setMode } = useThemeMode();
  const { prefs, setPrefs } = useStartupPrefs();

  const patchStartup = (patch: Partial<StartupPrefs>) => {
    void setPrefs({ ...prefs, ...patch });
  };

  const appearanceRows: SettingsRow[] = [
    {
      key: 'theme',
      label: '明暗',
      control: <Segmented value={preference} onChange={setMode} options={THEME_OPTIONS} />,
    },
  ];

  const startupRows: SettingsRow[] = [
    {
      key: 'autostart',
      label: '开机启动',
      control: (
        <Switch checked={prefs.autostart} onChange={(autostart) => patchStartup({ autostart })} />
      ),
    },
    {
      key: 'closeToTray',
      label: '关闭时最小化到托盘',
      control: (
        <Switch
          checked={prefs.closeToTray}
          onChange={(closeToTray) => patchStartup({ closeToTray })}
        />
      ),
    },
    {
      key: 'startInTray',
      label: '静默启动',
      control: (
        <Switch
          checked={prefs.startInTray}
          onChange={(startInTray) => patchStartup({ startInTray })}
        />
      ),
    },
  ];

  return (
    <Modal title="设置" width={SETTINGS_MODAL_WIDTH} open={open} onCancel={onClose} footer={null}>
      {/* 上下内边距写在自有层：antd bodyPadding:0 会压过 classNames.body 的 padding */}
      <Flex vertical gap={24} className={styles.content}>
        <SettingsSection title="外观" rows={appearanceRows} />
        <SettingsSection title="启动与关闭" rows={startupRows} />
      </Flex>
    </Modal>
  );
}
