# 架构说明

> tauri-sqlite-skeleton：Tauri v2 桌面应用骨架。Rust 负责后端能力（IPC、HTTP、数据库），React 负责界面，SQLite 嵌入式存储。剔除具体业务，复制改名即可起新项目。

本骨架的核心是一套「单向依赖 + 边界强制」的分层：前端只经类型化 IPC 拿数据，后端命令层不碰业务和 SQL，跨边界类型只在一处定义。

# 板块一・概览

## 一、技术栈

| 分类       | 选型                                                 | 说明                                   |
| ---------- | ---------------------------------------------------- | -------------------------------------- |
| 桌面框架   | Tauri v2                                             | 前端经 IPC 调用 Rust 能力              |
| 前端       | React 19 + TypeScript + Vite 8                       | 函数组件 + Hooks                       |
| UI 组件    | Ant Design 6                                         | CSS 变量换肤，前缀 `--app-*`           |
| 服务端状态 | TanStack Query 5                                     | 查询缓存、变更失效                     |
| 路由       | 暂不引入；扩展时统一用 TanStack Router               | 当前菜单键映射；后续与 Query 同生态    |
| 后端       | Rust 2021                                            | Tokio 异步运行时                       |
| 数据库     | SQLite + sqlx 0.9                                    | 运行时查询（非编译期宏）、bundled、WAL |
| HTTP       | reqwest 0.12                                         | rustls，免 OpenSSL                     |
| 本地持久化 | tauri-plugin-store                                   | 前端设置项 KV 存储                     |
| 跨边界类型 | ts-rs 10                                             | Rust DTO 生成 TS 类型                  |
| 工程质量   | Oxlint + Prettier + husky + lint-staged + commitlint | GitHub Actions CI                      |

## 二、整体形状

```
前端（React）
├─ features/<业务>/            页面 + hooks，只依赖 lib
│  ├─ XxxPage.tsx              展示与交互
│  └─ hooks/use-xxx.ts         TanStack Query 取数/写入
├─ components/                 Providers、主题等横切组件，不依赖 features
└─ lib/                        api（类型化 IPC）/ query / theme / store
                         │
                         ▼  invoke（命令名字符串 + 参数对象）
后端（Rust）
├─ commands/                   参数接收与转发，不写 SQL、不写校验
├─ services/                   业务编排与校验，拿连接池、调仓储、映射 DTO
├─ db/                         manager（连接/重连）→ pool → models（实体）→ 仓储函数
└─ dto/                        跨 IPC 边界类型，ts-rs 生成 TS 类型
```

# 板块二・架构约束

## 三、依赖规则（Oxlint 与 Cargo 编译期共同保证）

**后端**

- `commands → services → db` 单向；命令层不得直接写 SQL、不得跨层调用 db。文件同步属于编排，放在 `services/sync/`，不新增与 `db` 平级的顶层。

- `db` 不依赖 `services` / `commands`；`dto` 是叶子层，只依赖 serde/ts-rs，实体→DTO 的映射放在 `dto`（`ItemDto` 的 `From`）或 service（`SyncData::to_dto`），`dto` 不反向依赖 service。

- DB 实体不直接跨 IPC 返回，必须经 `dto` 映射，避免表结构变化直接漏到前端。

**前端**

- 组件不裸调 `invoke`，一律经 `src/lib/api` 的类型化函数。

- `features` 按功能页组织：页面级模块放 `features/<page>/`，页面私有组件与 hook 随页面走；跨页复用才上提到 `components` 或 `lib`。

- `lib`、`components` 属于横切内核，不得反向依赖 `features`，功能之间也不得横向 import；由 Oxlint `no-restricted-imports` 强制。

- 禁止循环依赖（`import/no-cycle` 强制）。

## 四、设计取舍

此处只讲「为什么」，具体实现与参数见对应模块章节。

- **连接可缺失**：数据库是弱依赖，文件被占用或目录未挂载时不应让整个应用不可用；优先保证 UI 起来，连接交给后台自愈恢复。

- **内存库单连接**：内存库的多个连接各自持有独立的库，单连接才能让测试看到同一份数据、结果可复现。

- **主题走外部 store**：把主题放在 React 树之外，首帧即可与系统明暗一致，避免挂载后切换主题导致闪白。

- **DTO 与实体分离**：让表结构演进与前端契约解耦，加字段不会意外改变对外类型；契约漂移交给 CI 拦截。

# 板块三・代码结构

## 五、目录总览

```
tauri-sqlite-skeleton/
├── .github/workflows/ci.yml     # CI：前端检查 + Rust fmt/clippy/test + 绑定漂移校验
├── .husky/                      # Git 钩子
├── src/                         # 前端源码
│   ├── components/              # 横切共享组件与布局外壳
│   │   ├── theme/
│   │   └── layout/
│   ├── features/                # 功能页：一个页面模块一个目录
│   │   ├── overview/            # 工作台：页面 + 私有卡片（含同步卡片与其 hooks）
│   │   └── items/               # 示例业务：条目管理
│   ├── lib/                     # 横切内核
│   │   ├── api/                 # 类型化 IPC 封装（bindings 为生成产物）
│   │   ├── query/
│   │   ├── store/
│   │   └── design-tokens/       # antd token 与主题装配
│   ├── styles/global.css        # 全局 reset 与 --app-* 变量
│   ├── App.tsx                  # 组合根：菜单键 → 页面映射
│   ├── main.tsx
│   └── vite-env.d.ts
├── src-tauri/                   # Rust 后端
│   ├── capabilities/default.json# Tauri 权限能力声明
│   ├── gen/schemas/             # 能力/窗口 schema（生成产物）
│   ├── icons/                   # 各平台应用图标
│   ├── migrations/0001_init.sql # SQL 迁移
│   ├── src/
│   │   ├── commands/
│   │   ├── services/            # 含 services/sync/（同步编排）
│   │   ├── db/
│   │   ├── dto/
│   │   ├── http/
│   │   ├── error.rs
│   │   ├── state.rs
│   │   ├── lib.rs
│   │   └── main.rs
│   ├── build.rs
│   ├── Cargo.toml
│   └── tauri.conf.json
├── tests/setup-dom.ts           # Vitest jsdom 环境初始化
├── .env.example                 # DATABASE_URL 用法示例
├── oxlint.config.ts             # Oxlint 配置（含类型感知、循环依赖与分层边界）
├── vite.shared.ts               # `@` 别名唯一来源，vite/vitest 共用
├── vite.config.ts               # Vite 配置
├── vitest.config.ts             # 测试与覆盖率配置
├── package.json
├── docs/                        # 项目文档目录
│   └── ARCHITECTURE.md
├── AGENTS.md
└── README.md

## 六、前端模块说明

### 6.1 入口与装配

| 文件                           | 职责                                                                       |
| ------------------------------ | -------------------------------------------------------------------------- |
| `src/main.tsx`                 | 创建根节点，挂载 `App`，引入全局样式，开启 `StrictMode`                    |
| `src/App.tsx`                  | 根组件，用 `Providers` 包裹业务页面                                        |
| `src/components/layout/`       | 应用外壳：左侧栏（品牌 / 菜单 / 设置）+ 右侧固定页头（当前菜单标题）与可滚动内容区 |
| `src/components/Providers.tsx` | 按序装配：`ThemeProvider` → `ThemedConfigProvider` → `QueryClientProvider` |

### 6.2 features（功能页，colocation）

`features` 只放功能页：一个菜单页一个模块，页面私有的组件与 hook 就近放，不跨页复用不上提。

| 模块 | 文件 | 职责 |
| ---- | ---- | ---- |
| `features/overview/` | `OverviewPage.tsx` | 工作台页：特性卡片、统计、同步卡片、横幅 |
| | `components/` | 页面私有卡片：`FeatureCards`、`StatsRow`、`WelcomeBanner`、`SyncStatusCard` |
| | `components/SyncStatusCard/hooks/` | `useSyncData` / `useSyncActions` / `useSyncPreview`，仅本卡片使用 |
| | `constants.ts` / `types.ts` | 工作台文案与数据类型 |
| | `index.ts` | 只导出 `OverviewPage` |
| `features/items/` | `ItemsPage.tsx` + `.module.css` | 示例业务页：列表、新增、删除（Popconfirm） |
| | `hooks/use-items.ts` | `useItems` / `useCreateItem` / `useDeleteItem`，变更后失效列表缓存 |
| | `ItemsPage.test.tsx` | 页面组件测试（jsdom 环境） |
| | `index.ts` | 桶文件，只导出页面与需复用的 hook |

约定：页面私有子组件放 `components/`，常量放 `constants.ts`，类型放 `types.ts`；菜单键 → 页面的映射只在 `App.tsx` 的 `PAGES: Record<MenuKey, ComponentType>` 一处。

### 6.3 lib（横切内核，禁止依赖 features）

| 路径                          | 职责                                                                                    |
| ----------------------------- | --------------------------------------------------------------------------------------- |
| `lib/api/ipc.ts`              | 集中登记 IPC 命令名常量 `Command`；`call<T>()` 统一入口，命令名受 `CommandName` 联合约束；`toErrorMessage` 归一错误 |
| `lib/api/items.ts`            | 条目相关类型化函数：`listItems` / `createItem` / `deleteItem`                           |
| `lib/api/health.ts`           | `dbStatus`（返回 ts-rs 生成的 `DbStatus`）                                              |
| `lib/api/sync.ts`             | 同步相关类型化函数：`getSyncData` / `setSyncConfig` / `pushSync` / `pullSync` / `getSyncPreview` |
| `lib/api/index.ts`            | api 桶文件                                                                              |
| `lib/api/bindings/`           | ts-rs 生成的 TS 类型（DTO 与枚举全部落在这里），**禁止手改**                            |
| `lib/api/ipc.test.ts`         | IPC 层测试；校验命令表与后端 `generate_handler!` 完全一致                                |
| `lib/query/query-client.ts`   | 创建 TanStack Query Client                                                              |
| `lib/store/settings-store.ts` | 封装 plugin-store：懒加载单例、`getSetting` / `setSetting`，autoSave 落盘               |
| `lib/design-tokens/tokens.ts` | antd 种子 token（品牌色、语义色、圆角、字号等），含暗色种子                             |
| `lib/design-tokens/components.ts` | 组件级 token 定制                                                                   |
| `lib/design-tokens/index.ts`  | 组装浅色 / 暗色 `ThemeConfig`，`cssVar.prefix = 'app'`                                  |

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

### 6.5 路由（暂不引入）

当前是单窗口两级菜单，导航状态只有 `App.tsx` 的 `activeKey`，页面由 `PAGES: Record<MenuKey, ComponentType>` 映射；没有深链接、前进后退、URL 分享的需求，因此不引入路由库，避免多出一层状态和一份依赖。

满足以下任一条再评估：页面多到需要嵌套布局或标签页；需要按页面 code split 压首屏；需要深链接或前进后退。

**选型：统一用 TanStack Router，不用 react-router。** 它与现有 TanStack Query 同生态，可在 router context 里复用同一个 `queryClient`，由 `ensureQueryData` 做预取，不必为两套生态各写一份集成。

落地要点：

- 路由表成为唯一来源：`MENU_ITEMS` 与 `MenuKey` 合并进路由定义，删掉 `App.tsx` 的 `activeKey` state，菜单选中态取当前 `pathname`，避免 URL 与 state 双写。

- 取数仍归 Query：loader 只调 `ensureQueryData` 预取，不在 loader 里另写请求逻辑，否则同一份数据会有两套加载路径和两套 loading 态。

- 桌面端用 hash history（打包后页面不是 http 协议，path 型 history 在刷新与深链下不可靠）。

## 七、后端模块说明

### 7.1 入口与注册

| 文件           | 职责                                                                                                                        |
| -------------- | --------------------------------------------------------------------------------------------------------------------------- |
| `src/main.rs`  | 二进制入口，调用 `tauri_sqlite_skeleton_lib::run()`；release 下关闭 Windows 控制台窗口                                      |
| `src/lib.rs`   | 初始化日志（文件 + stdout）、注册 store/dialog/单实例插件；`setup` 中初始化 `sync.json`、构建 `DbManager` 与 HTTP 客户端并托管为 `AppState`；`generate_handler!` 注册全部命令 |
| `src/state.rs` | `AppState`：持有 `DbManager`、reqwest `Client`、`ResolvedPaths` 与同步闸门 `sync_guard`，有状态资源统一挂这里               |
| `src/error.rs` | 统一错误 `AppError`（数据库、迁移、HTTP、配置、参数、不可用、同步），实现 `Serialize` 输出 `{ code, message }`；类型别名 `AppResult<T>` |

### 7.2 分层模块

| 层       | 文件                       | 职责                                                                                          |
| -------- | -------------------------- | --------------------------------------------------------------------------------------------- |
| commands | `commands/mod.rs`          | 模块导出与命令注册汇总                                                                        |
| commands | `commands/health.rs`       | `db_status`（数据库连通状态，返回 `DbStatusDto`），仅收参转发                                  |
| commands | `commands/items.rs`        | `list_items` / `create_item` / `delete_item`，仅收参转发                                      |
| commands | `commands/sync.rs`         | `get_sync_data` / `set_sync_config` / `sync_push` / `sync_pull` / `sync_preview`；push/pull 取 `sync_guard` 后转发 |
| services | `services/item_service.rs` | 入参校验（trim、非空、长度上限 200/2000）、调仓储、实体转 DTO                                 |
| services | `services/sync/mod.rs`     | 同步服务导出：`config`（读写与校验）、`engine`（push/pull）、`preview`（只读预览）            |
| services | `services/sync/data.rs`    | `SyncData` 持久化结构与 `sync.json` 原子读写、DTO 映射                                        |
| services | `services/sync/engine.rs`  | push/pull 编排：checkpoint、备份、schema 护栏、关池/重连、镜像、快照复制与状态落盘            |
| services | `services/sync/mirror.rs`  | 数据目录递归镜像：复制非受管条目并删除目标多余项，受管文件两侧跳过                            |
| services | `services/sync/snapshot.rs`| 快照命名、排序键、最新选择、保留份数清理；命名冲突返回错误而不 panic                          |
| services | `services/sync/config.rs`  | `ensure_initialized`（启动初始化/迁移）、`get_data`（纯读）、`set_remote_dir` 与路径校验      |
| db       | `db/mod.rs`                | 导出连接池类型 `DbPool` 与子模块                                                              |
| db       | `db/manager.rs`            | `DbManager`：有界重试与迁移、`get_pool` / `is_connected`、后台重连                            |
| db       | `db/pool.rs`               | 连接选项与连接池：WAL、外键、忙等待；文件库 4 连接、内存库 1 连接                             |
| db       | `db/paths.rs`              | 库位置解析（`DbTarget`：文件 / 内存）、`ResolvedPaths` 与受管文件名常量                       |
| db       | `db/models.rs`             | DB 实体 `Item`（`FromRow`）与入参结构 `NewItem`                                               |
| db       | `db/items.rs`              | 仓储函数：纯 SQL，返回实体；列表倒序（`created_at` + `rowid`）、插入 `RETURNING`、删除返回行数 |
| dto      | `dto/item.rs`              | `ItemDto`（出参）、`NewItemDto`（入参），`From<Item>` 映射，ts-rs 导出                        |
| dto      | `dto/sync.rs`              | `SyncDataDto`、`SyncPreviewDto` 与 `SyncDirection` / `SyncResultKind` 枚举，ts-rs 导出        |
| dto      | `dto/health.rs`            | `DbStatusDto` 枚举，ts-rs 导出                                                                |
| http     | `http/client.rs`           | 共享 reqwest 客户端：15 秒超时、统一 UA；含 `fetch_text` 示例                                 |

# 板块四・运行时数据流

## 八、一次请求的完整路径

以「新增条目」为例，下表描述一次调用中数据如何逐层流转与变形（各文件的静态职责见第六、七章）：

| 层       | 文件                                     | 数据流转                          |
| -------- | ---------------------------------------- | --------------------------------- |
| 页面     | `src/features/items/ItemsPage.tsx`       | 采集表单输入，触发提交            |
| hook     | `src/features/items/hooks/use-items.ts`  | 发起 mutation，成功后失效列表缓存 |
| api      | `src/lib/api/items.ts`                   | 把入参组装为命令参数对象          |
| 命令登记 | `src/lib/api/ipc.ts`                     | 解析对应命令名字符串              |
| 命令层   | `src-tauri/src/commands/items.rs`        | 不处理数据，原样透传给 service    |
| 服务层   | `src-tauri/src/services/item_service.rs` | trim 与长度校验，调仓储后转 DTO   |
| 仓储层   | `src-tauri/src/db/items.rs`              | 执行 SQL 落库，返回实体           |
| 实体     | `src-tauri/src/db/models.rs`             | 将结果行映射为结构体              |
| DTO      | `src-tauri/src/dto/item.rs`              | 转为跨边界类型，序列化回前端      |

## 九、IPC 命令清单

命令名在 `src/lib/api/ipc.ts` 的 `Command` 与 `lib.rs` 的 `generate_handler!` 中一一对应，`ipc.test.ts` 会读取后端注册表做双向校验。

| 命令名            | Rust 函数         | 前端函数        | 入参                        | 返回                           |
| ----------------- | ----------------- | --------------- | --------------------------- | ------------------------------ |
| `db_status`       | `db_status`       | `dbStatus`      | 无                          | `DbStatus`（`connected` / `unavailable`） |
| `list_items`      | `list_items`      | `listItems`     | 无                          | `ItemDto[]`                    |
| `create_item`     | `create_item`     | `createItem`    | `NewItemDto { name, note }` | `ItemDto`                      |
| `delete_item`     | `delete_item`     | `deleteItem`    | `id: string`                | `number`（受影响行数）         |
| `get_sync_data`   | `get_sync_data`   | `getSyncData`   | 无                          | `SyncDataDto`                  |
| `set_sync_config` | `set_sync_config` | `setSyncConfig` | `remoteDataDir: string`     | `SyncDataDto`                  |
| `sync_push`       | `sync_push`       | `pushSync`      | 无                          | `SyncDataDto`                  |
| `sync_pull`       | `sync_pull`       | `pullSync`      | 无                          | `SyncDataDto`                  |
| `sync_preview`    | `sync_preview`    | `getSyncPreview`| 无                          | `SyncPreviewDto`               |

## 十、数据库与迁移

### 10.1 库位置解析优先级

1. 环境变量 `DATABASE_URL`：只覆盖**库文件位置**（文件路径，或 `sqlite::memory:` / `:memory:`），数据目录不变；

2. 默认：`<应用数据目录>/app.db`，库文件、`sync.json`、`settings.json` 均直接放在 identifier 根目录。

数据目录恒为应用数据目录：`DATABASE_URL` 指向别处时，同步仍只镜像应用数据目录，不会把任意目录纳入镜像与删除范围。

无需启动外部数据库服务；文件库自动创建、WAL 模式。

### 10.2 迁移规则

- 迁移文件位于 `src-tauri/migrations/`，命名 `000X_xxx.sql`，由 `DbManager` 连接成功后通过 `sqlx::migrate!` 自动执行；

- 表结构变更只追加新文件，**不修改历史迁移**；

- 初始迁移 `0001_init.sql` 建示例表 `items(id, name, note, created_at)`。

### 10.3 数据同步（工作台卡片触发）

同步由工作台「数据同步」卡片经 IPC 触发，编排在 `services::sync`；路径解析复用 `resolve_paths`，全部用 `std::fs` 实现，跨平台且不依赖外部命令。同步覆盖整个数据目录，分两类处理：

- **目录镜像**：除受管文件（主库三件套、`app.db.bak`、`app.db.partial`、`sync.json` 及其 `.tmp`、`settings.json`、库快照及副档）外，所有文件与子目录递归镜像，目标侧多余项删除；受管文件两侧都不碰。`settings.json` 属于本机 UI 偏好，不跨设备同步。

- **push**：先 `checkpoint`（`PRAGMA wal_checkpoint(TRUNCATE)`）把 WAL 合回主库，再镜像数据目录，最后把主库复制为带时间戳快照 `app-YYYYMMDD-HHmm.db`（冲突带秒 / 序号，不覆盖），云盘只保留最近 3 份；成功后把本机 schema 版本（`_sqlx_migrations` 最大版本）写入 `sync.json`。

- **pull**：先做 schema 护栏（云端记录的版本高于本机时直接拒绝，避免旧版应用拉新版库后迁移失败）；把本机库备份为 `app.db.bak`；取云盘最新快照（无快照则回退 legacy `app.db`）；关闭连接池释放 Windows 文件占用；镜像后用 `.partial` 临时文件 + rename 替换本地库；最后确保重连。失败信息带备份路径，可手工回滚。

- 云盘目录在同步卡片修改：点「选择目录」走系统目录框，后端校验（必填、绝对路径、目录真实存在、不在应用数据目录内）通过后写入 `sync.json`，立即生效；未配置目录时卡片禁用推送/拉取。

- `sync.json` 的创建与旧 `local-config.json` 迁移在启动阶段完成（`ensure_initialized`），读取接口保持纯读；写入走临时文件 + rename，解析失败只告警、不覆盖原文件。

- push/pull 由 `AppState.sync_guard` 串行化；成功与失败都写回 `sync.json`。pull 覆盖本机、不可撤销，前端用 Popconfirm 标危险操作二次确认，并在弹窗里比较本机与云盘快照时间给出方向提示。

## 十一、配置与安全

| 项           | 位置                         | 说明                                                                                                      |
| ------------ | ---------------------------- | --------------------------------------------------------------------------------------------------------- |
| 应用标识     | `tauri.conf.json`            | `productName`、`identifier`（`com.taurisqliteskeleton`）、窗口标题与尺寸（1200×800，最小 900×600）        |
| 构建联动     | `tauri.conf.json`            | dev 前跑 `pnpm dev:web`（端口 1420），build 前跑 `pnpm build:web`，产物目录 `../dist`                     |
| CSP          | `tauri.conf.json`            | 限制 script/connect/object 等来源，禁止 `frame-ancestors`                                                 |
| 能力权限     | `capabilities/default.json`  | 作用于 `main` 窗口，授予 `core:default`、`store:default` 与 `dialog:default`                              |
| 前端设置     | plugin-store `settings.json` | 主题偏好等 KV，autoSave 自动落盘；属于本机偏好，不参与同步镜像                            |
| 后端同步数据 | `sync.json`                  | `remoteDataDir`（云盘目录）+ 最近同步状态（含 schema 版本），camelCase；工作台同步卡片维护，旧 `local-config.json` 自动迁移 |

# 板块五・工程化与操作指南

## 十二、测试与工程化

### 12.1 测试体系

- Vitest 双项目：`node` 环境跑 `.test.ts`，`jsdom` 环境跑 `.test.tsx`（setup 文件 `tests/setup-dom.ts`）；

- 覆盖率 v8，门槛：语句 / 行 60、分支 50、函数 60；bindings、`index.ts`、`types.ts`、`.d.ts` 不计入；

- Rust 单测内联于各模块，`cargo test` 使用内存库、零外部依赖，同时重新生成 ts-rs 绑定。

### 12.2 CI（.github/workflows/ci.yml）

- 前端任务：`format:check` → `lint` → `typecheck` → `test` → `test:coverage`（覆盖率门槛在 CI 实际执行）；

- Rust 任务（ubuntu）：`cargo fmt --check` → `cargo clippy -D warnings` → `cargo test --all`；

- Rust 任务（windows-latest）：`cargo test --all`，覆盖文件占用、reparse point 等只在 Windows 暴露的行为；

- 最后 `git diff --exit-code -- src/lib/api/bindings` 校验共享类型无漂移；枚举与 DTO 全部生成到该目录。

### 12.3 提交约定

- Conventional Commits，简体中文，格式 `<type>[scope]: <中文描述>`，只写一行标题；

- husky + lint-staged 提交前自动 Oxlint/Prettier/rustfmt，不绕过钩子；

- 未明确要求不主动 commit /push。

## 十三、常用命令

```

# 前端（项目根目录）

pnpm install # 安装依赖并挂载 husky
pnpm dev # Tauri 开发模式（首次编译 Rust 较慢）
pnpm dev:web # 仅前端，假数据调试布局
pnpm build:web # 前端生产构建
pnpm typecheck # TS 类型检查
pnpm lint # Oxlint
pnpm format:check # Prettier 检查
pnpm test # 前端单测
pnpm test:coverage # 覆盖率

# Rust（src-tauri 目录下）

cargo check
cargo clippy --all-targets -- -D warnings
cargo fmt --all -- --check
cargo test # 单测并生成 ts-rs 绑定

# 覆盖库位置

# DATABASE_URL=<文件路径|sqlite::memory:>

```

## 十四、新增一组业务的落点清单

前端（`src/features/<name>/`）：

1. 新建 `XxxPage.tsx` 页面与 `hooks/use-xxx.ts`；

2. `index.ts` 导出页面与可复用 hook；

3. 私有子组件放 `components/`，常量 `constants.ts`、类型 `types.ts`；

4. `components/layout/types.ts` 的 `MenuKey` 加键、`constants.ts` 的 `MENU_ITEMS` 加菜单项，`App.tsx` 的 `PAGES` 补页面（`Record<MenuKey, ComponentType>` 会强制补齐）。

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

5. 替换 `features/items` 与后端 items 相关文件、`migrations/0001_init.sql`；同步相关保留在 `services/sync/`，如需去掉同步能力，一并删 `commands/sync.rs`、`dto/sync.rs`、`services/sync/` 与 `lib.rs` 的注册；

6. 同步 `lib/api/ipc.ts` 的 `Command` 与 `lib.rs` 的 `generate_handler!`；

7. `lib/design-tokens/tokens.ts` 改品牌色；如改 CSS 变量前缀，同步 `lib/design-tokens/index.ts` 与 `styles/global.css`。
```
