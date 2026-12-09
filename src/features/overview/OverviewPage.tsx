import { Typography } from 'antd';
import FeatureCards from './components/FeatureCards';
import StatsRow from './components/StatsRow';
import SyncStatusCard from './components/SyncStatusCard';
import WelcomeBanner from './components/WelcomeBanner';
import { WELCOME_TEXT } from './constants';
import styles from './OverviewPage.module.css';

/** 工作台首页：标题区 + 特性卡片 + 统计 + 同步 + 横幅 */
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
