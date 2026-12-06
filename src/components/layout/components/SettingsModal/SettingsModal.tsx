import { useEffect } from 'react';
import { App, Button, Form, Input, Modal, Segmented, Tooltip, Typography } from 'antd';
import { QuestionCircleOutlined } from '@ant-design/icons';
import { open } from '@tauri-apps/plugin-dialog';
import { useThemeMode } from '@/components/theme';
import type { ThemeMode } from '@/components/theme';
import { useSaveSyncConfig, useSyncConfig } from '@/features/settings/hooks/use-sync-config';
import { SETTINGS_MODAL_WIDTH } from '../../constants';
import styles from './SettingsModal.module.css';

type SettingsModalProps = {
  open: boolean;
  onClose: () => void;
};

type SyncFormValues = {
  remoteDataDir: string;
};

/** 设置弹窗：主题模式切换 + 云盘同步地址，内容超长时 body 内部滚动 */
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

/** 弹窗内容：关闭时整体卸载，表单与查询生命周期跟弹窗走 */
function SettingsModalBody() {
  const { message } = App.useApp();
  const { preference, setMode } = useThemeMode();
  const [form] = Form.useForm<SyncFormValues>();
  const syncConfig = useSyncConfig();
  const saveSyncConfig = useSaveSyncConfig();

  const remoteDataDir = syncConfig.data?.remoteDataDir;

  // 配置拉回来后回填表单；后端已带初始值，不会是空串
  useEffect(() => {
    form.setFieldValue('remoteDataDir', remoteDataDir);
  }, [form, remoteDataDir]);

  // 目录只能通过系统选择框挑选，选完立即落盘，不设保存按钮
  const handlePickDirectory = async () => {
    try {
      const picked = await open({
        directory: true,
        multiple: false,
        defaultPath: form.getFieldValue('remoteDataDir') || undefined,
      });
      if (typeof picked !== 'string') return;
      saveSyncConfig.mutate(picked, {
        onSuccess: (data) => {
          form.setFieldValue('remoteDataDir', data.remoteDataDir);
          message.success('同步地址已更新');
        },
        onError: (error) => message.error(String(error)),
      });
    } catch {
      message.error('当前环境不支持目录选择');
    }
  };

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
        <Form
          form={form}
          layout="vertical"
          requiredMark={false}
          disabled={syncConfig.isLoading || saveSyncConfig.isPending}
        >
          <Form.Item
            name="remoteDataDir"
            className={styles.field}
            label={
              <span className={styles.label}>
                <span className={styles.labelText}>
                  云盘同步地址
                  <Tooltip title="同步命令会把本机应用数据（含数据库快照、附件等）推送到该云盘目录，选择后立即生效；目录不存在会报错">
                    <QuestionCircleOutlined className={styles.labelIcon} />
                  </Tooltip>
                </span>
                <span onMouseDown={(event) => event.preventDefault()}>
                  <Button type="text" size="small" onClick={handlePickDirectory}>
                    选择目录
                  </Button>
                </span>
              </span>
            }
            rules={[{ required: true, whitespace: true, message: '请选择云盘同步目录' }]}
          >
            <Input disabled placeholder="请选择目录" />
          </Form.Item>
        </Form>
      </div>
    </>
  );
}
