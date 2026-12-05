# 架构说明

> tauri-sqlite-skeleton：Tauri v2 桌面应用骨架。Rust 负责后端能力（IPC、HTTP、数据库），React 负责界面，SQLite 嵌入式存储。剔除具体业务，复制改名即可起新项目。

本骨架的核心是一套「单向依赖 + 边界强制」的分层：前端只经类型化 IPC 拿数据，后端命令层不碰业务和 SQL，跨边界类型只在一处定义。

## 一、技术栈

| 分类       | 选型                                                 | 说明                                                      |
| ---------- | ---------------------------------------------------- | --------------------------------------------------------- |
| 桌面框架   | Tauri v2                                             | 前端经 IPC 调用 Rust 能力                                 |
| 前端       | React 19 + TypeScript + Vite 8                       | 函数组件 + Hooks                                          |
| UI 组件    | Ant Design 6                                         | CSS 变量换肤，前缀 `--app-*`                              |
| 服务端状态 | TanStack Query 5                                     | 查询缓存、变更失效                                        |
| 后端       | Rust 2021                                            | Tokio 异步运行时                                          |
| 数据库     | SQLite + sqlx 0.9                                    | 运行时查询（非编译期宏），sqlx bundled 静态链接，WAL 模式 |
| HTTP       | reqwest 0.12                                         | rustls，免 OpenSSL 依赖                                   |
| 本地持久化 | tauri-plugin-store                                   | 前端设置项 KV 存储                                        |
| 跨边界类型 | ts-rs 10                                             | Rust DTO 生成 TS 类型                                     |
| 工程质量   | Oxlint + Prettier + husky + lint-staged + commitlint | GitHub Actions CI                                         |

## 二、整体形状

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

## 三、依赖规则（Oxlint 与 Cargo 编译期共同保证）

**后端**

- `commands → services → db` 单向；命令层不得直接写 SQL、不得跨层调用 db。
- `db` 不依赖 `services` / `commands`；`dto` 只依赖 `db::models`（用于 `From` 映射）。
- DB 实体不直接跨 IPC 返回，必须经 `dto` 映射，避免表结构变化直接漏到前端。

**前端**

- 组件不裸调 `invoke`，一律经 `src/lib/api` 的类型化函数。
- 禁止跨 `features` 引用对方的私有实现；共享的东西上提到 `components` 或 `lib`。
- `lib`、`components` 属于横切内核，不得反向依赖 `features`（设计约定，当前无工具自动强制）。
- 禁止循环依赖（`import/no-cycle` 强制）。

## 四、目录总览

```
tauri-sqlite-skeleton/
├── .github/workflows/ci.yml     # CI：前端检查 + Rust fmt/clippy/test + 绑定漂移校验
├── .husky/                      # Git 钩子
├── src/                         # 前端源码
│   ├── components/              # 横切共享组件
│   │   ├── theme/               # 主题 Provider 与外部 store
│   │   └── Providers.tsx        # 全局 Provider 装配
│   ├── features/                # 按业务功能组织
│   │   └── items/               # 示例业务：条目管理
│   ├── lib/                     # 横切内核
│   │   ├── api/                 # 类型化 IPC 封装（bindings 为生成产物）
│   │   ├── query/               # QueryClient
│   │   ├── store/               # tauri-plugin-store 封装
│   │   └── theme/               # antd 主题 token 与组件级定制
│   ├── styles/global.css        # 全局样式与 CSS 变量
│   ├── App.tsx                  # 应用根组件
│   ├── main.tsx                 # 前端挂载入口
│   └── vite-env.d.ts            # Vite 类型声明
├── src-tauri/                   # Rust 后端
│   ├── capabilities/default.json# Tauri 权限能力声明
│   ├── gen/schemas/             # 能力/窗口 schema（生成产物）
│   ├── icons/                   # 各平台应用图标
│   ├── migrations/0001_init.sql # SQL 迁移，按序号追加
│   ├── src/
│   │   ├── commands/            # 命令层：收参转发
│   │   ├── services/            # 服务层：业务编排与校验
│   │   ├── db/                  # 连接管理、连接池、实体、仓储
│   │   ├── dto/                 # 跨 IPC 边界 DTO
│   │   ├── http/                # reqwest 客户端封装
│   │   ├── config/              # 本机配置文件读写
│   │   ├── error.rs             # 统一错误类型
│   │   ├── state.rs             # Tauri 托管状态 AppState
│   │   ├── lib.rs               # 应用构建、插件与命令注册
│   │   └── main.rs              # 二进制入口，仅转发到 lib
│   ├── build.rs                 # Tauri 构建脚本
│   ├── Cargo.toml               # Rust 依赖清单
│   └── tauri.conf.json          # Tauri 应用配置
├── tests/setup-dom.ts           # Vitest jsdom 环境初始化
├── .env.example                 # DATABASE_URL 用法示例
├── oxlint.config.ts             # Oxlint 配置（含类型感知与循环依赖检查）
├── vite.config.ts               # Vite 配置（含 `@` 别名）
├── vitest.config.ts             # 测试与覆盖率配置
├── package.json                 # 前端依赖与脚本
├── docs/                        # 项目文档目录
│   └── ARCHITECTURE.md          # 架构与骨架说明
├── AGENTS.md                    # AI 协作约定
└── README.md                    # 项目自述
```

## 五、一次请求的完整路径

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

## 六、前端模块说明

### 6.1 入口与装配

| 文件                           | 职责                                                                       |
| ------------------------------ | -------------------------------------------------------------------------- |
| `src/main.tsx`                 | 创建根节点，挂载 `App`，引入全局样式，开启 `StrictMode`                    |
| `src/App.tsx`                  | 根组件，用 `Providers` 包裹业务页面                                        |
| `src/components/Providers.tsx` | 按序装配：`ThemeProvider` → `ThemedConfigProvider` → `QueryClientProvider` |

### 6.2 features（业务功能，colocation）

`src/features/items/` 为示例业务，新增业务照此新建目录：

| 文件                 | 职责                                                    |
| -------------------- | ------------------------------------------------------- |
| `ItemsPage.tsx`      | 页面组件：收集输入、调用 hooks、渲染列表与表单          |
| `ItemsPage.test.tsx` | 页面组件测试（jsdom 环境）                              |
| `hooks/use-items.ts` | `useItems` 查询列表；`useCreateItem` 变更后失效列表缓存 |
| `index.ts`           | 桶文件，只导出页面与需复用的 hook                       |

约定：私有子组件放 `components/`，常量放 `constants.ts`，类型放 `types.ts`。

### 6.3 lib（横切内核，禁止依赖 features）

| 路径                          | 职责                                                                                    |
| ----------------------------- | --------------------------------------------------------------------------------------- |
| `lib/api/ipc.ts`              | 集中登记 IPC 命令名常量 `Command`；统一调用入口 `call<T>()`，组件不出现硬编码命令字符串 |
| `lib/api/items.ts`            | 条目相关类型化函数：`listItems` / `createItem` / `deleteItem`                           |
| `lib/api/health.ts`           | `healthCheck` / `dbStatus`                                                              |
| `lib/api/index.ts`            | api 桶文件                                                                              |
| `lib/api/bindings/`           | ts-rs 生成的 TS 类型（`ItemDto.ts`、`NewItemDto.ts`），**禁止手改**                     |
| `lib/api/ipc.test.ts`         | IPC 层测试                                                                              |
| `lib/query/query-client.ts`   | 创建 TanStack Query Client                                                              |
| `lib/store/settings-store.ts` | 封装 plugin-store：懒加载单例、`getSetting` / `setSetting`，autoSave 落盘               |
| `lib/theme/tokens.ts`         | antd 种子 token（品牌色、语义色、圆角、字号等），含暗色种子                             |
| `lib/theme/components.ts`     | 组件级 token 定制                                                                       |
| `lib/theme/index.ts`          | 组装浅色 / 暗色 `ThemeConfig`，`cssVar.prefix = 'app'`                                  |

### 6.4 主题组件（components/theme）

| 文件                       | 职责                                                                       |
| -------------------------- | -------------------------------------------------------------------------- |
| `constants.ts`             | 主题模式类型、存储键、三态循环顺序（light → dark → system）                |
| `store.ts`                 | 主题外部 store：偏好持久化、系统明暗监听、`html[data-theme]` 写入、hydrate |
| `utils.ts`                 | 模式解析、DOM 属性同步等工具                                               |
| `theme-context.ts`         | 对外暴露 `useThemeMode` 的 React Context                                   |
| `ThemeProvider.tsx`        | 挂载时 hydrate 主题偏好，基于 `useSyncExternalStore` 订阅                  |
| `ThemedConfigProvider.tsx` | 依据生效模式向 antd `ConfigProvider` 传入对应主题                          |
| `index.ts`                 | 统一导出                                                                   |

## 七、后端模块说明

### 7.1 入口与注册

| 文件           | 职责                                                                                                                                                                        |
| -------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `src/main.rs`  | 二进制入口，调用 `tauri_sqlite_skeleton_lib::run()`；release 下关闭 Windows 控制台窗口                                                                                      |
| `src/lib.rs`   | 初始化日志、注册 store 插件；`setup` 中解析路径、构建 `DbManager` 与 HTTP 客户端并托管为 `AppState`；后台建立数据库连接，失败进入重连循环；`generate_handler!` 注册全部命令 |
| `src/state.rs` | `AppState`：持有 `DbManager`、reqwest `Client`、`ResolvedPaths`，后续有状态资源统一挂这里                                                                                   |
| `src/error.rs` | 统一错误 `AppError`（数据库、迁移、HTTP、配置、参数、不可用），实现 `Serialize` 以纯文本返回前端；类型别名 `AppResult<T>`                                                   |

### 7.2 分层模块

依赖方向严格单向：**commands → services → db**。

| 层       | 文件                       | 职责                                                                                                                  |
| -------- | -------------------------- | --------------------------------------------------------------------------------------------------------------------- |
| commands | `commands/mod.rs`          | 模块导出与命令注册汇总                                                                                                |
| commands | `commands/health.rs`       | `health_check`（IPC 通道）、`db_status`（数据库连通状态）                                                             |
| commands | `commands/items.rs`        | `list_items` / `create_item` / `delete_item`，仅收参转发                                                              |
| services | `services/item_service.rs` | 取连接池、入参校验（trim、非空、长度上限 200/2000）、调仓储、实体转 DTO                                               |
| db       | `db/mod.rs`                | 导出连接池类型 `DbPool` 与子模块                                                                                      |
| db       | `db/manager.rs`            | `DbManager`：连接可缺失，3 次有界重试 + 迁移，`get_pool` / `is_connected`（SELECT 1）/ 5 秒周期后台重连，全程不 panic |
| db       | `db/pool.rs`               | 连接选项与连接池：文件库 WAL、外键、NORMAL 同步、5 秒忙等待、最大 4 连接；内存库强制单连接                            |
| db       | `db/paths.rs`              | 路径解析（`DbTarget`：文件 / 内存）、`DATABASE_URL` 解析、`ResolvedPaths`                                             |
| db       | `db/models.rs`             | DB 实体 `Item`（`FromRow`）与入参结构 `NewItem`                                                                       |
| db       | `db/items.rs`              | 仓储函数：纯 SQL，返回实体；列表按创建时间倒序、插入 `RETURNING`、删除返回受影响行数                                  |
| dto      | `dto/item.rs`              | `ItemDto`（出参）、`NewItemDto`（入参），`From<Item>` 映射，ts-rs 导出到 bindings                                     |
| http     | `http/client.rs`           | 构建共享 reqwest 客户端：15 秒超时、统一 UA；含 `fetch_text` 示例                                                     |
| config   | `config/mod.rs`            | `LocalConfig`（`dataDir` 字段），读写数据目录下 `local-config.json`，文件缺失 / 损坏回退默认值                        |

## 八、IPC 命令清单

命令名在 `src/lib/api/ipc.ts` 的 `Command` 与 `lib.rs` 的 `generate_handler!` 中一一对应。

| 命令名         | Rust 函数      | 前端函数      | 入参                        | 返回                           |
| -------------- | -------------- | ------------- | --------------------------- | ------------------------------ |
| `health_check` | `health_check` | `healthCheck` | 无                          | `string`（"ok"）               |
| `db_status`    | `db_status`    | `dbStatus`    | 无                          | `"connected" \| "unavailable"` |
| `list_items`   | `list_items`   | `listItems`   | 无                          | `ItemDto[]`                    |
| `create_item`  | `create_item`  | `createItem`  | `NewItemDto { name, note }` | `ItemDto`                      |
| `delete_item`  | `delete_item`  | `deleteItem`  | `id: string`                | `number`（受影响行数）         |

## 九、数据库与迁移

### 9.1 库位置解析优先级

1. 环境变量 `DATABASE_URL`：文件路径，或 `sqlite::memory:` / `:memory:`（内存库）；
2. 数据目录下 `local-config.json` 的 `dataDir`（相对路径相对基础目录解析）；
3. 默认：`<应用数据目录>/data/app.db`。

无需启动任何外部数据库服务；文件库自动创建、WAL 模式。

### 9.2 迁移规则

- 迁移文件位于 `src-tauri/migrations/`，命名 `000X_xxx.sql`，由 `DbManager` 连接成功后通过 `sqlx::migrate!` 自动执行；
- 表结构变更只追加新文件，**不修改历史迁移**；
- 初始迁移 `0001_init.sql` 建示例表 `items(id, name, note, created_at)`。

## 十、配置与安全

| 项           | 位置                         | 说明                                                                                           |
| ------------ | ---------------------------- | ---------------------------------------------------------------------------------------------- |
| 应用标识     | `tauri.conf.json`            | `productName`、`identifier`（`com.fanyu.taurisite`）、窗口标题与尺寸（1200×800，最小 900×600） |
| 构建联动     | `tauri.conf.json`            | dev 前跑 `pnpm dev:web`（端口 1420），build 前跑 `pnpm build:web`，产物目录 `../dist`          |
| CSP          | `tauri.conf.json`            | 限制 script/connect/object 等来源，禁止 `frame-ancestors`                                      |
| 能力权限     | `capabilities/default.json`  | 作用于 `main` 窗口，授予 `core:default` 与 `store:default`                                     |
| 前端设置     | plugin-store `settings.json` | 主题偏好等 KV，autoSave 自动落盘                                                               |
| 后端本机配置 | `data/local-config.json`     | 当前仅 `dataDir`，camelCase                                                                    |

## 十一、测试与工程化

### 11.1 测试体系

- Vitest 双项目：`node` 环境跑 `.test.ts`，`jsdom` 环境跑 `.test.tsx`（setup 文件 `tests/setup-dom.ts`）；
- 覆盖率 v8，门槛：语句 / 行 60、分支 50、函数 60；bindings、`index.ts`、`types.ts`、`.d.ts` 不计入；
- Rust 单测内联于各模块，`cargo test` 使用内存库、零外部依赖，同时重新生成 ts-rs 绑定。

### 11.2 CI（.github/workflows/ci.yml）

- 前端任务：`format:check` → `lint` → `typecheck` → `test`；
- Rust 任务：`cargo fmt --check` → `cargo clippy -D warnings` → `cargo test --all`；
- 最后 `git diff --exit-code -- src/lib/api/bindings` 校验共享类型无漂移。

### 11.3 提交约定

- Conventional Commits，简体中文，格式 `<type>[scope]: <中文描述>`，只写一行标题；
- husky + lint-staged 提交前自动 Oxlint/Prettier/rustfmt，不绕过钩子；
- 未明确要求不主动 commit / push。

## 十二、设计取舍

- **连接可缺失**：`DbManager` 不 panic、不阻塞启动；数据库文件被占用或云盘未挂载时，UI 仍能起来，后台重连后自动恢复。
- **内存库单连接**：`sqlite::memory:` 下多连接会各自独立，因此强制 `max_connections = 1`，测试才可复现。
- **主题走外部 store**：`useSyncExternalStore` + `html[data-theme]`，首帧即与系统明暗一致，避免闪白；antd 用 `cssVar.prefix` 统一换肤。
- **DTO 与实体分离**：实体加字段不会意外改变前端契约；ts-rs 让漂移在 CI 里被 `git diff` 抓住。

## 十三、常用命令

```
# 前端（项目根目录）
pnpm install          # 安装依赖并挂载 husky
pnpm dev              # Tauri 开发模式（首次编译 Rust 较慢）
pnpm dev:web          # 仅前端，假数据调试布局
pnpm build:web        # 前端生产构建
pnpm typecheck        # TS 类型检查
pnpm lint             # Oxlint
pnpm format:check     # Prettier 检查
pnpm test             # 前端单测
pnpm test:coverage    # 覆盖率

# Rust（src-tauri 目录下）
cargo check
cargo clippy --all-targets -- -D warnings
cargo fmt --all -- --check
cargo test            # 单测并生成 ts-rs 绑定

# 覆盖库位置
# DATABASE_URL=<文件路径|sqlite::memory:>
```

## 十四、新增一组业务的落点清单

前端（`src/features/<name>/`）：

1. 新建 `XxxPage.tsx` 页面与 `hooks/use-xxx.ts`；
2. `index.ts` 导出页面与可复用 hook；
3. 私有子组件放 `components/`，常量 `constants.ts`、类型 `types.ts`。

后端（`src-tauri/src/`）：

1. `db/models.rs` 加实体，`db/<name>.rs` 加仓储函数；
2. `dto/<name>.rs` 加 DTO，带 `#[ts(export, export_to = "../../src/lib/api/bindings/<Type>.ts")]`；
3. `services/<name>_service.rs` 加校验与编排；
4. `commands/<name>.rs` 加命令并在 `commands/mod.rs` 导出；
5. `lib.rs` 的 `generate_handler!` 追加命令；
6. 表结构变更追加 `migrations/000X_xxx.sql`。

前端 api 层：

1. `lib/api/ipc.ts` 的 `Command` 加常量；
2. `lib/api/<name>.ts` 写类型化函数并在 `index.ts` 导出。

收尾：在 `src-tauri` 下跑 `cargo test` 重新生成 bindings，再跑 `pnpm typecheck` 与 `pnpm test`。

## 十五、复制为新项目的改名清单

1. `package.json` 的 `name`；
2. `src-tauri/Cargo.toml` 的 `package.name`、`[lib] name`、`[[bin]] name`、`default-run`；
3. `src-tauri/src/main.rs` 的 `xxx_lib::run()`；
4. `tauri.conf.json` 的 `productName`、`identifier`、窗口 `title`，以及 `index.html` 的 `<title>`；
5. 替换 `features/items` 与后端 items 相关文件、`migrations/0001_init.sql`；
6. 同步 `lib/api/ipc.ts` 的 `Command` 与 `lib.rs` 的 `generate_handler!`；
7. `lib/theme/tokens.ts` 改品牌色；如改 CSS 变量前缀，同步 `lib/theme/index.ts` 与 `styles/global.css`。
