# 架构说明

本骨架的核心是一套「单向依赖 + 边界强制」的分层：前端只经类型化 IPC 拿数据，后端命令层不碰业务和 SQL，跨边界类型只在一处定义。

## 一、整体形状

```
┌──────────────────────────── 前端（React） ────────────────────────────┐
│ features/<业务>/            页面 + hooks，只依赖 lib                   │
│   ├── XxxPage.tsx           展示与交互                                 │
│   └── hooks/use-xxx.ts      TanStack Query 取数/写入                   │
│ components/                 Providers、主题等横切组件，不依赖 features │
│ lib/                        api（类型化 IPC）/ query / theme / store    │
└───────────────────────────────┬───────────────────────────────────────┘
                     invoke（命令名字符串 + 参数对象）
┌───────────────────────────────┴───────────────────────────────────────┐
│ commands/    参数接收与转发，不写 SQL、不写校验                         │
│ services/    业务编排与校验，拿连接池、调仓储、映射 DTO                 │
│ db/          manager（连接/重连）→ pool → models（实体）→ 仓储函数      │
│ dto/         跨 IPC 边界类型，ts-rs 生成 TS 类型                        │
└───────────────────────────────────────────────────────────────────────┘
```

## 二、依赖规则（ESLint 与 Cargo 编译期共同保证）

**后端**

- `commands → services → db` 单向；命令层不得直接写 SQL、不得跨层调用 db。
- `db` 不依赖 `services` / `commands`；`dto` 只依赖 `db::models`（用于 `From` 映射）。
- DB 实体不直接跨 IPC 返回，必须经 `dto` 映射，避免表结构变化直接漏到前端。

**前端**

- 组件不裸调 `invoke`，一律经 `src/lib/api` 的类型化函数。
- 禁止跨 `features` 引用对方的私有实现；共享的东西上提到 `components` 或 `lib`。
- `lib`、`components` 属于横切内核，不得反向依赖 `features`（`import/no-restricted-paths` 强制）。
- 禁止循环依赖（`import/no-cycle` 强制）。

## 三、一次请求的完整路径

以「新增条目」为例，逐层对应文件：

| 层       | 文件                                     | 职责                                               |
| -------- | ---------------------------------------- | -------------------------------------------------- |
| 页面     | `src/features/items/ItemsPage.tsx`       | 收集输入、调用 hook、渲染                          |
| hook     | `src/features/items/hooks/use-items.ts`  | `useMutation` 调 api，成功后让列表缓存失效         |
| api      | `src/lib/api/items.ts`                   | 包一层 `call<T>(Command.CreateItem, { input })`    |
| 命令登记 | `src/lib/api/ipc.ts`                     | 命令名字符串集中登记，杜绝散落硬编码               |
| 命令层   | `src-tauri/src/commands/items.rs`        | 收参、转发给 service                               |
| 服务层   | `src-tauri/src/services/item_service.rs` | 校验（trim、非空、长度）、取连接池、调仓储、转 DTO |
| 仓储层   | `src-tauri/src/db/items.rs`              | 纯 SQL，返回实体                                   |
| 实体     | `src-tauri/src/db/models.rs`             | 表结构映射                                         |
| DTO      | `src-tauri/src/dto/item.rs`              | 跨边界类型 + ts-rs 导出                            |

## 四、新增一组业务的落点清单

前端（`src/features/<name>/`）：

1. `XxxPage.tsx` 页面组件；
2. `hooks/use-xxx.ts` 取数与写入；
3. `index.ts` 只导出页面与需要复用的 hook；
4. 私有子组件放 `components/`，常量放 `constants.ts`，类型放 `types.ts`。

后端（`src-tauri/src/`）：

1. `db/models.rs` 加实体，`db/<name>.rs` 加仓储函数；
2. `dto/<name>.rs` 加 DTO（带 `#[ts(export, export_to = "../../src/lib/api/bindings/<Type>.ts")]`）；
3. `services/<name>_service.rs` 加服务（校验 + 编排）；
4. `commands/<name>.rs` 加命令，并在 `commands/mod.rs` 注册；
5. `lib.rs` 的 `generate_handler!` 追加命令；
6. 表结构变更写新的 `migrations/000X_xxx.sql`，不改历史迁移。

前端 api 层：

1. `src/lib/api/ipc.ts` 的 `Command` 加常量；
2. `src/lib/api/<name>.ts` 写类型化函数，`index.ts` 导出。

最后跑 `cargo test`（重新生成 bindings）和 `pnpm typecheck`。

## 五、几个刻意的设计取舍

- **连接可缺失**：`DbManager` 不 panic、不阻塞启动；数据库文件被占用或云盘未挂载时，UI 仍能起来，后台重连后自动恢复。
- **内存库单连接**：`sqlite::memory:` 下多连接会各自独立，因此强制 `max_connections = 1`，测试才可复现。
- **主题走外部 store**：`useSyncExternalStore` + `html[data-theme]`，首帧即与系统明暗一致，避免闪白；antd 用 `cssVar.prefix` 统一换肤。
- **DTO 与实体分离**：实体加字段不会意外改变前端契约；ts-rs 让漂移在 CI 里被 `git diff` 抓住。
