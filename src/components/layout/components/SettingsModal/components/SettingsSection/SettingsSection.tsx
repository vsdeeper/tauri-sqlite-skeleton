import { Flex, Listy, Typography } from 'antd';
import type { SettingsRow } from '../../types';
import styles from './SettingsSection.module.css';

type SettingsSectionProps = {
  title: string;
  rows: SettingsRow[];
};

/** 设置分组：标题 + 描边卡片内的「标签 / 控件」列表 */
export default function SettingsSection({ title, rows }: SettingsSectionProps) {
  return (
    <Flex vertical gap={12}>
      <Typography.Text strong>{title}</Typography.Text>
      <Listy
        items={rows}
        rowKey={(row) => row.key}
        rowHoverable={false}
        itemRender={(row) => (
          <Flex align="center" justify="space-between" gap={12}>
            <Typography.Text type={row.disabled ? 'secondary' : undefined}>
              {row.label}
            </Typography.Text>
            {row.control}
          </Flex>
        )}
        classNames={{ root: styles.card }}
      />
    </Flex>
  );
}
