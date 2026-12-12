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
docs/                     非全平台能力说明（应用平台差异说明.md）
src/
  features/               功能页：一个页面模块一个目录
    overview/             工作台页 + 私有卡片（含数据同步卡片及其 hooks）
    items/                示例页：页面 + hooks 就近放置（换成自己的业务目录）
  components/             跨功能共享组件（Providers、theme、color-picker、layout 外壳）
  lib/
    api/                  类型化 IPC 封装；bindings/ 由 ts-rs 生成，禁止手改
    query/                TanStack Query Client
    design-tokens/        主题 token 与组件级定制
    store/                tauri-plugin-store 封装
  types/                  跨模块共享的类型
  constants/              跨模块共享的常量；generated/ 由 cargo test 从 Rust 生成，禁止手改
  utils/                  跨模块共享的纯函数（日期格式化等）
  styles/                 全局 reset 与 --app-* 变量
src-tauri/src/            Rust 后端源码
  commands/               Tauri 命令，仅做参数接收与转发
  services/               领域服务，业务编排与校验；services/sync/ 为同步编排
  app_info.rs             应用级常量（应用名）
  color_picker.rs         屏幕取色（仅 Windows 吸色）
  db/                     连接管理、连接池、实体模型与仓储
  dto/                    跨 IPC 边界的 DTO，与 DB 实体解耦
  http/                   reqwest 客户端封装
  error/ state/           统一错误、托管状态
  migrations/             SQL 迁移，按序号追加
```

分层与依赖规则见 [AGENTS.md](./AGENTS.md)。

## 换成一个新项目需要改的地方

按顺序替换，全部是纯文本，无逻辑牵连：

1. **目录与包名**：`package.json` 的 `name`；`src-tauri/Cargo.toml` 的 `package.name`、`[lib] name`、`[[bin]] name`、`default-run`；`src-tauri/src/main.rs` 里的 `xxx_lib::run()`。

2. **应用标识**：`src-tauri/tauri.conf.json` 的 `productName`、`identifier`（如 `com.yourapp`）；应用显示名只改 `src-tauri/src/app_info.rs` 的 `APP_NAME`，窗口标题、托盘提示、侧边栏品牌区与网页标题都从这里取（改完跑一次 `cargo test` 重新生成前端常量）。

3. **业务代码**：把 `src/features/items` 与后端 `commands/items.rs`、`services/item_service.rs`、`db/items.rs`、`db/models.rs`、`dto/item.rs` 一起替换成自己的第一组业务；`migrations/0001_init.sql` 改成自己的建表语句。

4. **IPC 登记表**：`src/lib/api/ipc.ts` 的 `Command` 常量，与 `lib.rs` 的 `generate_handler!` 一一对应。

5. **视觉**：`src/lib/design-tokens/tokens.ts` 改品牌色；CSS 变量前缀 `--app-*` 由 `cssVar.prefix` 决定，如需改成自己的名字，同时改 `src/lib/design-tokens/index.ts` 与 `src/styles/global.css`。

6. **应用图标**：准备一张 1024×1024、透明背景的正方形 PNG，在项目根目录运行：

   ```
   pnpm exec tauri icon path/to/app-icon.png
   ```

   命令来自开发依赖 `@tauri-apps/cli`，无需全局安装；会覆盖 `src-tauri/icons/` 下的全部图标，文件名与 `tauri.conf.json` 的 `bundle.icon` 一致，配置不用改。托盘图标取自默认窗口图标，会一起更新。其中 `icon.ico` 用于 Windows 的 MSI / NSIS 安装包与窗口图标，`icon.icns` 用于 macOS 打包，`Square*Logo.png`、`StoreLogo.png` 只在打包 MSIX 上架 Microsoft Store 时使用。图标在编译 Rust 时嵌入程序（Windows 下 `icon.ico` 还会作为 exe 资源），改完需重启 `pnpm dev` 触发重新编译；安装包图标在 `pnpm build` 时生效。重启后窗口仍是旧图标，说明增量编译没有重新嵌入，在 `src-tauri` 下执行 `cargo clean -p tauri-sqlite-skeleton`（包名以 `Cargo.toml` 的 `package.name` 为准）后再启动；窗口已是新图标而任务栏、资源管理器仍显示旧图标，则是 Windows 图标缓存所致，重启资源管理器或注销即可刷新。

7. **同步数据**：`sync.json` 的 `remoteDataDir` 改成新项目对应的云盘备份目录（也可在工作台同步卡片用目录选择框修改）。

改完执行 `pnpm typecheck && pnpm test && cargo test`（在 `src-tauri` 下），会重新生成 `src/lib/api/bindings/`（ts-rs 类型）与 `src/constants/generated/`（Rust 常量）。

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
# 库文件默认创建在应用数据目录（identifier 目录）下的 app.db，sync.json 同目录
# 覆盖库位置：DATABASE_URL=<文件路径|sqlite::memory:>

# Rust（在 src-tauri 下）
cargo check
cargo clippy --all-targets -- -D warnings
cargo fmt --all -- --check
cargo test               # 同时生成 ts-rs 绑定到 src/lib/api/bindings、常量到 src/constants/generated
```

## 数据同步

数据同步在工作台「数据同步」卡片内闭环，经 IPC 调用 Rust 同步服务（`services::sync`），路径解析与主应用共用同一套逻辑，同步范围覆盖整个数据目录：

- 除受管文件（主库三件套、`app.db.bak`、`app.db.partial`、`app.db.snapshot`、`sync.json`、`settings.json`、同步标记 `.app-sync`、库快照及副档）外的所有文件与子目录做递归镜像，目标侧多余项一并删除；`settings.json` 是本机 UI 偏好，不跨设备同步。

- 主库 `app.db` 单独写成带时间戳快照、保留最近 3 份；同步配置与状态统一记录在 `sync.json`，写入走临时文件 + rename。`sync.json` 是本机私有文件，不上云盘。

- `sync.json` 包含云盘目录 `remoteDataDir` 与最近一次同步状态（方向、结果、时间、快照名、错误信息、schema 版本）；点卡片上的「选择目录」走系统目录框，选完校验后立即生效。未配置目录时卡片禁用推送/拉取。

- 云盘目录必须是空文件夹（首次选定时写入同步标记 `.app-sync`）或之前已用于本应用同步的文件夹（带标记，或含本应用快照，后者会补写标记）；不能是磁盘根目录，也不能与应用数据目录互相包含。缺少标记的目录拒绝推送/拉取，避免镜像误删其他文件。

- 「推送到云盘」：`VACUUM INTO` 生成一致快照 + 镜像资产 + 复制快照到云盘（快照名用系统本地时间，界面原样显示）；「从云盘拉取」：先下载最新快照并做完整性与 schema 版本校验（不通过则本机不动）+ 备份本机库为 `app.db.bak` + 关闭连接池 + 镜像资产 + 清理残留 WAL 副档后替换本地库，云盘无快照时拒绝拉取（覆盖本机、不可撤销，需二次确认，失败信息带备份路径）。

- push/pull 由后端互斥串行化，同步进行中关窗或退出会等同步完成后再退出；应用启用单实例，避免两个进程同时操作同一份库与云盘目录；日志写入应用日志目录，release 下也可排障。

更多约定见 [AGENTS.md](./AGENTS.md)。平台受限能力（如屏幕取色、标题栏配色）见 [docs/应用平台差异说明.md](./docs/应用平台差异说明.md)。

## 可直接删除的示例

以下内容只为演示能力，换成真实业务时可整块删除：

- `src-tauri/src/http/` 与 `AppState.http`：reqwest 客户端示例，当前没有调用点；
- `src/components/layout/components/PlaceholderPage/`：未建设页面的占位组件；
- 工作台 `StatsRow` 的统计数字是静态演示值。

## 约定

- 对话、代码注释、提交说明默认使用中文简体。

- 未明确要求不主动 commit /push。

- 提交走 Conventional Commits，格式 `<type>[scope]: <中文描述>`，只写一行标题。

- 跨 IPC 的类型只在 Rust 侧定义，TS 侧一律用 ts-rs 生成结果，避免手写漂移。
