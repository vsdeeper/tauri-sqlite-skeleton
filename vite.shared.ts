import { fileURLToPath, URL } from 'node:url';

/**
 * 前端路径别名唯一来源，vite 与 vitest 共用。
 * tsconfig.app.json 的 paths 需与此保持一致（tsconfig 不能 import TS 文件）。
 */
export const alias = {
  '@': fileURLToPath(new URL('./src', import.meta.url)),
};
