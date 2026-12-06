# AGENTS.md

本文件为 AI 编码助手提供本项目的工作约定。Claude Code 等工具通过 `CLAUDE.md` 以 `@AGENTS.md` 方式导入本文件。

## 项目简介

tauri-sqlite-skeleton：Tauri v2 桌面应用骨架，Rust 负责后端能力（IPC、HTTP、数据库），React 负责界面，SQLite 嵌入式存储。

## 技术栈

- **桌面框架**：Tauri v2
- **前端**：React 19 + TypeScript + Vite 8 + Ant Design 6 + TanStack Query 5
- **后端**：Rust 2021，sqlx（运行时查询）、reqwest（rustls）、tauri-plugin-store、ts-rs
- **数据库**：嵌入式 SQLite（WAL），默认在应用数据目录，无外部服务
- **工程质量**：Oxlint + Prettier + husky + lint-staged + commitlint，GitHub Actions CI

## 工作方式

- 对话、代码注释、提交说明默认使用中文简体。
- 拿不准或存在冲突时先询问再改，不擅自替用户决定；需要确认选择时保持选择模式。
- 未明确要求不主动 commit / push；改动前先对齐相邻文件习惯，新功能先判断落点（见 docs/ARCHITECTURE.md）。

## 目录结构

```
src/                      前端源码
  features/               按功能组织，页面与 hooks colocation
  components/             跨功能共享组件（theme、Providers）
  lib/
    api/                  类型化 IPC 封装；bindings/ 为 ts-rs 生成，禁止手改
    query/                TanStack Query Client
    theme/                主题 token 与组件定制入口
    store/                tauri-plugin-store 封装
src-tauri/src/            Rust 后端源码
  commands/               Tauri 命令，仅做参数接收与转发
  services/               领域服务，业务编排与校验
  db/                     连接管理、连接池、实体与仓储
  dto/                    跨 IPC 边界 DTO，与 DB 实体解耦
  sync/                   数据同步模块（目录镜像、checkpoint、快照、push/pull）
  bin/sync.rs             同步 CLI 入口
  http/                   reqwest 客户端封装
  config/ error/ state/   配置、统一错误、托管状态
```

## 分层与依赖规则

- 后端单向依赖：`commands → services → db`，命令层不得直接写 SQL 或跨层调用。
- 前端组件不得裸调 `invoke`，一律经 `src/lib/api` 的类型化封装。
- 路径别名：`@` 指向 `src`（tsconfig、vite、vitest 三处同步）。
- 禁止循环依赖，由 Oxlint `import/no-cycle` 强制。
- DB 实体不直接跨 IPC 返回，必须经 `dto` 层映射。
- 禁止跨功能 import 对方私有实现；横切内核（lib、components）不依赖具体功能。

## 代码组织约定

- 一个公开组件一个目录（PascalCase），测试、样式、子文件就近 colocation；仅单文件且无样式时可平铺。
- 带样式的组件统一走「三件套」目录：`Xxx/Xxx.tsx`（实现）、`Xxx/Xxx.module.css`（私有样式）、`Xxx/index.ts`（桶导出）。
- 模块根组件直接放模块根目录、与模块级 `index.ts` 同级，不再额外套一层文件夹；`components/` 下平级子组件各自文件夹化。
- 样式统一用 CSS Modules（`*.module.css`，Vite 原生支持），组件内 `import styles from './Xxx.module.css'` 引用；`global.css` 只保留全局 reset、`--app-*` 变量与通用骨架类。
- 主文件不内联子组件、常量或 Hook，分别拆到子目录、`constants.ts`、`hooks/`。
- `types` 与 `constants` 分离：类型只放 types，运行时值放 constants。
- Hook 以 `useXxx` 命名，按「就近上提」定落点，不为空目录占位。
- 避免单文件多职责，也不过度抽象。

## 注释约定

- 注释只写「为什么」不写「是什么」，显而易见的不写。
- 业务函数补基本说明注释（职责、入参/返回要点）。
- 防回归注释只写在真实修错的行上，新增代码不写「勿再踩」类表述。

## 细则规则

- 按路径生效的 antd 前端细则写在 `agent-rules/`，源文件带 frontmatter（`description`、`alwaysApply`、`paths`）。
- 改完运行 `pnpm rules:render`，生成 `.cursor/rules/` 与 `.claude/rules/`；两套产物为生成文件，禁止手改。
- `pnpm rules:check` 校验产物无漂移，`pnpm test` 中包含同样校验。
- 当前规则：
  - `antd-app-hooks.md`：Popconfirm 二次确认、`App.useApp()`、禁止静态 message/modal
  - `antd-form.md`：antd Form 与占位、多行输入、数字输入、字段说明、标签行操作
  - `antd-modal.md`：`mask.closable`、框内滚动
  - `antd-select.md`：Select `allowClear`
  - `antd-table.md`：middle 尺寸、link 行操作
  - `modal-actions.md`：弹窗按钮纯文字
  - `css-modules.md`：CSS Modules 引用方式、`--app-*` 变量、`:global` 覆盖边界

## 常用命令

```bash
# 前端
pnpm dev                 # Tauri 开发模式
pnpm build:web           # 前端生产构建
pnpm typecheck           # TS 类型检查
pnpm lint                # Oxlint
pnpm format:check        # Prettier 检查
pnpm test                # 前端测试
pnpm test:coverage       # 覆盖率（门槛：语句/行 60、分支 50、函数 60）
pnpm rules:render        # 从 agent-rules 生成 .cursor/.claude 规则
pnpm rules:check         # 校验生成产物无漂移

# 数据库：嵌入式 SQLite，无需启动服务
# 覆盖库位置：DATABASE_URL=<文件路径|sqlite::memory:>

# Rust（在 src-tauri 下）
cargo check
cargo clippy --all-targets -- -D warnings
cargo fmt --all -- --check
cargo test               # 同时生成 ts-rs 绑定到 src/lib/api/bindings

# 数据同步（在 src-tauri 下，独立 bin）
cargo run --bin data-sync -- checkpoint   # WAL 合回主库
cargo run --bin data-sync -- push         # 本地 → 云盘快照
cargo run --bin data-sync -- pull         # 云盘快照 → 本地
# 追加 --yes 跳过确认与风险中止
```

## 数据同步

- 同步为独立 CLI（bin `data-sync`），不依赖 Tauri 运行时；数据目录解析与主应用共用 `db::paths::resolve_paths`。
- 同步覆盖整个数据目录：非受管文件与子目录递归镜像（目标多余项删除）；主库走快照、配置单独处理，受管文件镜像时两侧跳过。
- 配置文件 `local-config.json` 位于应用数据根目录（identifier 目录），仅一个字段 `remoteDataDir`：云盘备份目录，push/pull 的目标；留空或文件缺失时回退内置默认目录。
- 库文件与配置文件均直接放在 identifier 根目录。
- push 写带时间戳的快照 `app-YYYYMMDD-HHmm.db`（不覆盖、冲突带秒/序号），云盘只保留最近 3 份；pull 取最新快照，先写临时文件再替换，避免失败丢本地库。
- 风险检测：存在 `-wal/-shm`（应用可能在跑）默认中止；mtime 与同步方向不一致时要求确认。先关应用或执行 `checkpoint` 再同步。

## 共享类型

- Rust DTO 用 `ts-rs` 生成 TS 类型，`cargo test` 时写入 `src/lib/api/bindings/`。
- 生成目录已被 Prettier/Oxlint 忽略；CI 会校验绑定无漂移，改 DTO 后必须重新生成并提交。

## 提交约定

- 采用 Conventional Commits，描述用中文，格式 `<type>[scope]: <中文描述>`。
- 只写一行标题：不加 body，不罗列改了哪些文件、为何改。
- 提交前 husky 自动执行 lint-staged 与 commitlint，不要绕过钩子。
