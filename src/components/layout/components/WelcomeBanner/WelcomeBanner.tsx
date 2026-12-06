import { Button } from 'antd';
import { BANNER_BUTTON_TEXT, BANNER_TEXT, BANNER_TITLE } from '../../constants';
import styles from './WelcomeBanner.module.css';

/** 工作台底部渐变横幅 */
export default function WelcomeBanner() {
  return (
    <section className={styles.banner}>
      <div className={styles.content}>
        <h3 className={styles.title}>{BANNER_TITLE}</h3>
        <p className={styles.text}>{BANNER_TEXT}</p>
        <Button type="primary">{BANNER_BUTTON_TEXT}</Button>
      </div>
      <span className={styles.decor} />
    </section>
  );
}
