import { DatabaseOutlined } from '@ant-design/icons';
import { APP_NAME } from '../../constants';
import styles from './AppBrand.module.css';

/** 侧边栏顶部品牌区：logo + 应用名 */
export default function AppBrand() {
  return (
    <div className={styles.brand}>
      <span className={styles.logo}>
        <DatabaseOutlined />
      </span>
      <span className={styles.name}>{APP_NAME}</span>
    </div>
  );
}
