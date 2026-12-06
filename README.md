# tauri-sqlite-skeleton

Tauri v2 + React 19 + 嵌入式 SQLite 的桌面应用骨架。保留「分层 + 类型化 IPC + 工程化约束」，剔除具体业务，复制后改名即可起新项目。

## 技术栈

- **桌面框架**：Tauri v2

- **前端**：React 19 + TypeScript + Vite 8 + Ant Design 6 + TanStack Query 5

- **后端**：Rust 2021，sqlx（运行时查询，非编译期宏）、reqwest（rustls）、tauri-plugin-store、ts-rs

- **数据库**：嵌入式 SQLite（sqlx bundled 静态链接，WAL 模式），默认在应用数据目录，无需外部数据库

- **工程质量**：Oxlint + Prettier + husky + lint-staged + commitlint + GitHub Actions

## 快速开始

```
pnpm install          # 安装前端依赖（postinstall 会装 husky 钩子）
pnpm dev              # Tauri 开发模式（首次编译 Rust 较慢）
pnpm dev:web          # 只跑前端，用假数据调试布局时更方便
```

## 目录结构

```
src/                      前端源码
  features/items/         按功能组织：页面 + hooks 就近放置（换成自己的业务目录）
  components/             跨功能共享组件（Providers、theme）
  lib/
    api/                  类型化 IPC 封装；bindings/ 由 ts-rs 生成，禁止手改
    query/                TanStack Query Client
    theme/                主题 token 与组件级定制
    store/                tauri-plugin-store 封装
  styles/                 全局样式与 CSS 变量
src-tauri/src/            Rust 后端源码
  commands/               Tauri 命令，仅做参数接收与转发
  services/               领域服务，业务编排与校验
  db/                     连接管理、连接池、实体模型与仓储
  dto/                    跨 IPC 边界的 DTO，与 DB 实体解耦
  sync/                   数据同步模块（checkpoint、快照、push/pull）
  bin/sync.rs             同步 CLI 入口
  http/                   reqwest 客户端封装
  config/ error/ state/   配置、统一错误、托管状态
  migrations/             SQL 迁移，按序号追加
```

分层与依赖规则见 [ARCHITECTURE.md](./docs/ARCHITECTURE.md)。

## 换成一个新项目需要改的地方

按顺序替换，全部是纯文本，无逻辑牵连：

1. **目录与包名**：`package.json` 的 `name`；`src-tauri/Cargo.toml` 的 `package.name`、`[lib] name`、`[[bin]] name`、`default-run`；`src-tauri/src/main.rs` 里的 `xxx_lib::run()`。

2. **应用标识**：`src-tauri/tauri.conf.json` 的 `productName`、`identifier`（如 `com.yourapp`）、窗口 `title`；`index.html` 的 `<title>`。

3. **业务代码**：把 `src/features/items` 与后端 `commands/items.rs`、`services/item_service.rs`、`db/items.rs`、`db/models.rs`、`dto/item.rs` 一起替换成自己的第一组业务；`migrations/0001_init.sql` 改成自己的建表语句。

4. **IPC 登记表**：`src/lib/api/ipc.ts` 的 `Command` 常量，与 `lib.rs` 的 `generate_handler!` 一一对应。

5. **视觉**：`src/lib/theme/tokens.ts` 改品牌色；CSS 变量前缀 `--app-*` 由 `cssVar.prefix` 决定，如需改成自己的名字，同时改 `src/lib/theme/index.ts` 与 `src/styles/global.css`。

6. **本机配置**：`local-config.json` 的 `remoteDataDir` 改成新项目对应的云盘备份目录。

改完执行 `pnpm typecheck && pnpm test && cargo test`（在 `src-tauri` 下），ts-rs 会重新生成 `src/lib/api/bindings/`。

## 常用命令

```
# 前端
pnpm dev                 # Tauri 开发模式
pnpm build:web           # 前端生产构建
pnpm typecheck           # TS 类型检查
pnpm lint                # Oxlint
pnpm format:check        # Prettier 检查
pnpm test                # 前端测试
pnpm test:coverage       # 覆盖率（门槛：语句/行 60、分支 50、函数 60）

# 数据库：嵌入式 SQLite，无需启动服务
# 库文件默认创建在应用数据目录（identifier 目录）下的 app.db，local-config.json 同目录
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
```

## 数据同步

数据同步由独立 CLI（bin `data-sync`）承担，不依赖 Tauri 运行时，路径解析与主应用共用同一套逻辑，同步范围覆盖整个数据目录：

- 除受管文件外的所有文件与子目录（附件、资产等）做递归镜像，目标侧多余项一并删除；
- 主库 `app.db` 单独写成带时间戳快照、保留最近 3 份；`local-config.json` 单独复制/合并。

- 配置文件 `local-config.json` 仅一个字段：

  - `remoteDataDir`：云盘备份目录，push/pull 的目标；可在应用设置页用目录选择框修改，首次生成配置时写入内置初始目录。

- `checkpoint`：把 WAL 合回主库；`push`：镜像资产 + 写库快照；`pull`：镜像资产 + 取最新快照替换本地库。

- 同步前检测 `-wal/-shm` 风险并比对修改时间，确认后才执行；追加 `--yes` 可跳过确认。

完整机制见 [ARCHITECTURE.md](./docs/ARCHITECTURE.md)。

## 约定

- 对话、代码注释、提交说明默认使用中文简体。

- 未明确要求不主动 commit /push。

- 提交走 Conventional Commits，格式 `<type>[scope]: <中文描述>`，只写一行标题。

- 跨 IPC 的类型只在 Rust 侧定义，TS 侧一律用 ts-rs 生成结果，避免手写漂移。
