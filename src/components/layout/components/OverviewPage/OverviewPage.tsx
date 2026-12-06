import { Typography } from 'antd';
import FeatureCards from '../FeatureCards';
import StatsRow from '../StatsRow';
import SyncStatusCard from '../SyncStatusCard';
import WelcomeBanner from '../WelcomeBanner';
import { WELCOME_TEXT } from '../../constants';
import styles from './OverviewPage.module.css';

/** 工作台首页：标题区 + 特性卡片 + 统计 + 横幅 */
export default function OverviewPage() {
  return (
    <div className={styles.page}>
      <Typography.Title level={4} className={styles.title}>
        工作台
      </Typography.Title>
      <Typography.Paragraph type="secondary" className={styles.welcome}>
        {WELCOME_TEXT}
      </Typography.Paragraph>
      <FeatureCards />
      <StatsRow />
      <SyncStatusCard />
      <WelcomeBanner />
    </div>
  );
}
