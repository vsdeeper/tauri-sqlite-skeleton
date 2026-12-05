import { defineConfig } from 'oxlint';

export default defineConfig({
  ignorePatterns: [
    'dist',
    'coverage',
    'src-tauri',
    'node_modules',
    'src/lib/api/bindings',
    '*.config.*',
  ],
  // react、import 非默认插件，需显式启用；写入即覆盖默认插件集
  plugins: ['react', 'import', 'typescript'],
  options: {
    // 类型感知规则由 tsgolint 后端（内嵌 TS 7.0）执行
    typeAware: true,
  },
  rules: {
    'react/rules-of-hooks': 'error',
    'react/only-export-components': ['warn', { allowConstantExport: true }],
    'import/no-cycle': ['error', { ignoreExternal: true }],
  },
  overrides: [
    {
      files: ['**/*.{ts,tsx}'],
      env: { browser: true },
    },
    {
      files: ['scripts/**/*.mjs'],
      env: { node: true },
    },
  ],
});
