---
description: 组件样式用 CSS Modules，颜色走 --app-* 变量，仅覆盖 antd 内部样式时才用 global 选择器
alwaysApply: false
paths:
  - 'src/**/*.module.css'
---

# CSS Modules

组件私有样式一律用与组件同名的 `Xxx.module.css`，与 `Xxx.tsx`、`index.ts` 放在同一组件目录。类名用 camelCase，组件内通过 `styles.xxx` 引用：

```tsx
import styles from './AppBrand.module.css';

export default function AppBrand() {
  return <div className={styles.brand}>...</div>;
}
```

## 颜色与主题变量

颜色、背景、边框、圆角等优先引用 antd 生成的 `--app-*` 变量，不写死色值，保证明暗主题切换时自动跟随：

```css
.brand {
  color: var(--app-color-text-base);
  border-inline-end: 1px solid var(--app-color-border-secondary);
}
```

## global 选择器的使用边界

CSS Modules 默认局部作用域，类名编译后带哈希，不会污染全局。只有需要覆盖 antd 组件内部样式时才用 `:global`，并收窄在组件根类内部：

```css
.card :global(.ant-card-body) {
  padding: 16px;
}
```

不要在 `*.module.css` 里写 `body`、`#root` 等全局选择器或 reset 规则，全局内容统一放 `src/styles/global.css`。
