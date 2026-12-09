---
description: 不要用 CSS Modules 硬盖 antd 已声明的 padding/margin；间距写在自有内容层，覆盖用 styles 或 theme token
alwaysApply: false
paths:
  - 'src/**/*.tsx'
  - 'src/**/*.module.css'
---

# antd 样式优先级

antd 6 用 CSS-in-JS 注入组件样式（如 Modal `bodyPadding: 0`），选择器权重通常压过 CSS Modules 挂在 `classNames` 上的类。给 `classNames.body` / `classNames.content` 写 `padding`、`margin` 等 **antd 已声明的属性**，经常看起来「写了没生效」。

## 间距与内边距

需要多出来的上下左右空隙时，包一层自己的容器，padding/margin 写在这层上，不要指望盖掉 antd 的 body/header padding：

```tsx
<Modal title="设置" open={open} onCancel={onClose} footer={null}>
  <div className={styles.content}>{children}</div>
</Modal>
```

```css
.content {
  padding-block-start: 12px;
}
```

## 确需改 antd 自身属性时

按这个顺序，仍不要用 Modules 去硬盖：

1. 组件 `styles` / `classNames` 只调 antd **未独占** 或文档允许的外观（如滚动 `max-height`、`overflow`）。
2. 全局一致的组件度量用主题 `components.Modal` 等 token（如 `headerMarginBottom`）。
3. 最后才用 CSS Modules 里收窄的 `:global(.ant-xxx)`，且只覆盖必要属性。

```tsx
// ❌ classNames 上的 padding 常被 antd bodyPadding:0 清掉
<Modal classNames={{ body: styles.body }} />
```

```css
/* ❌ */
.body {
  padding-block-start: 12px;
}
```

```tsx
// ✅ 空隙写在自有内容层
<Modal>
  <div className={styles.content}>{children}</div>
</Modal>
```
