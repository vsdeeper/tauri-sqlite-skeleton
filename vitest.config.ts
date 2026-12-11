import { defineConfig } from 'vitest/config';
import react from '@vitejs/plugin-react';
import { fileURLToPath, URL } from 'node:url';
import { alias } from './vite.shared.ts';

export default defineConfig({
  plugins: [react()],
  resolve: {
    alias,
  },
  test: {
    coverage: {
      provider: 'v8',
      include: ['src/**/*.{ts,tsx}'],
      exclude: [
        '**/*.test.*',
        '**/types.ts',
        '**/index.ts',
        '**/*.d.ts',
        'src/lib/api/bindings/**',
        'src/constants/generated/**',
        // 应用入口只做挂载，无逻辑可测
        'src/main.tsx',
      ],
      reporter: ['text', 'html', 'json-summary'],
      thresholds: {
        statements: 60,
        functions: 60,
        branches: 50,
        lines: 60,
      },
    },
    projects: [
      {
        extends: true,
        test: {
          name: 'node',
          environment: 'node',
          include: ['src/**/*.test.ts', 'scripts/**/*.test.mjs'],
        },
      },
      {
        extends: true,
        test: {
          name: 'dom',
          environment: 'jsdom',
          include: ['src/**/*.test.tsx'],
          setupFiles: [fileURLToPath(new URL('./tests/setup-dom.ts', import.meta.url))],
        },
      },
    ],
  },
});
