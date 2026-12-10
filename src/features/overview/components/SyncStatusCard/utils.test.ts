import { describe, expect, it } from 'vitest';
import { formatSnapshotTime } from './utils';

describe('formatSnapshotTime', () => {
  it('分钟精度的快照名按文件名时间原样展示', () => {
    expect(formatSnapshotTime('app-20261210-2305.db')).toBe('2026-12-10 23:05');
  });

  it('带秒与序号的快照名保留秒并附上序号', () => {
    expect(formatSnapshotTime('app-20261210-230530.db')).toBe('2026-12-10 23:05:30');
    expect(formatSnapshotTime('app-20261210-230530-2.db')).toBe('2026-12-10 23:05:30 #2');
  });

  it('无法识别的名称原样返回', () => {
    expect(formatSnapshotTime('app.db')).toBe('app.db');
    expect(formatSnapshotTime('backup-20261210-1452.db')).toBe('backup-20261210-1452.db');
  });
});
