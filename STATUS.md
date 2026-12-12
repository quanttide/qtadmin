# qtadmin 状态报告

> 更新日期：2026-12-12
> 当前分支：`main`（与 `origin/main` 同步）
> 最新 commit：`3ce106d`（2026-11-29，`fix: 资产契约查找路径改为 .quanttide/asset/contract.toml（符合规范）`）
> 仓级版本：`pyproject.toml` 0.1.1；根 `CHANGELOG.md` 最新已发布版本 [0.1.1]（2026-06-28），另存 [Unreleased] 条目

定位与四分边界见 [AGENTS.md](AGENTS.md)：qtadmin 为对内监控面板，以数据指标与验收方式为准。下列四个 scope 的代码均在仓内，事实来源限定为各 scope 的 CHANGELOG、版本文件、git log、ROADMAP、AGENTS/README 自述与本次实测。

## 总览

| Scope | 技术栈 | 最新版本 | 最近一次代码/元数据提交 | 本次实测 |
|-------|--------|----------|--------------------------|----------|
| `src/cli/` | Rust（cargo，edition 2021） | 0.1.0-alpha.3（2026-11-29） | `3ce106d` 2026-11-29 | `cargo test` 通过，18 项（14 单元 + 4 集成） |
| `src/provider/` | Go（`go.mod` go 1.26.4） | 0.1.2（2026-12-12） | `088d727` 2026-12-12（身份接入、部署链路、超时修复） | `go test ./...` 通过，15 个测试函数；线上 `https://api.quanttide.com/qtadmin/healthz` 返 200、`/qtadmin/me` 无凭据 401 |
| `src/site/` | React 19 + TypeScript + Vite + ESLint | 0.1.0（2026-09-08） | `37e4140` 2026-09-08（初始化） | `npm run build` 通过；无测试脚本与测试文件 |
| `src/studio/` | Flutter（本机 3.44.9 stable；CI 固定 3.44.8） | 0.2.0-alpha.1（CHANGELOG 无日期；tag `studio/v0.2.0-alpha.1` 指向 2026-08-11） | `af7dcf2` 2026-08-11 | `flutter test` 通过，24 项 |

---

## CLI（`src/cli/`）

> 位置：`src/cli/`
> 技术栈：Rust（cargo，edition 2021；clap / serde / serde_json / toml / walkdir）
> 最新版本：0.1.0-alpha.3（`Cargo.toml`，CHANGELOG 记 2026-11-29）

### 版本历史

| 版本 | 日期 | 内容 |
|------|------|------|
| 0.1.0-alpha.3 | 2026-11-29 | `domain asset maintain`：契约驱动的第二大脑通用资产维护（资产名/路径/布局/迁移边读契约，内置通用契约可覆盖）；API 参考 `docs/api-references/domain/asset-maintain.md` |
| 0.1.0-alpha.2 | 2026-11-22 | 新增 `activity` 二级命令（`qtadmin activity qtclass`）；骨架输出改读 `CARGO_PKG_VERSION` |
| 0.1.0-alpha.1 | 2026-11-06 | 四命令骨架 `entity` / `domain` / `adapter` / `category` |
| 0.0.17 | 2026-07-03 | `share` 命令（私仓脱敏发布公仓） |
| 0.0.2 | 2026-06-16 | Python → Rust 全量迁移（clap，单二进制） |
| 0.0.1 | 2026-04-07 | 首个版本 |

### 当前状态

- 源码 1219 行：`src/{cli.rs, cli_config.rs, lib.rs, main.rs}`、`src/domain/asset/{contract.rs, maintain.rs, mod.rs}`
- 五命令结构：`entity` / `domain` / `adapter` / `category` / `activity`；其中 `domain asset maintain` 已接本地数据源（契约查找顺序：`--rules` → `QTADMIN_DOMAIN_ASSET_CONTRACT` → 向上查找 `.quanttide/asset/contract.toml` → 内置第二大脑通用契约）
- 本仓内无 `.quanttide/asset/contract.toml`，`maintain` 走内置契约
- 测试：`cargo test` 通过，18 项（14 单元 + 4 集成），2026-12-12 实测；CHANGELOG [0.1.0-alpha.3] 记「12 个单元测试 + 4 个集成测试」
- API 参考：`docs/api-references/README.md`、`activity/qtclass.md`、`domain/asset-maintain.md`；设计正本 `docs/dev-guide/cli.md`

### 规划进度

`src/cli/ROADMAP.md` 按版本组织，无勾选框：

- 当前状态：0.1.0-alpha.2 已发、0.1.0-alpha.3 代码与 CHANGELOG 已就位（ROADMAP 原文「待发」）
- 下一版本：0.1.0-alpha.4，就绪条件「随下一轴数据源接入或结构冲刷结果」
- 未开始：alpha 迭代（用各仓真实 `data/context` 跑 `--check` / `--dry-run` 摸底）、0.1.0 结构定型、结构定型后分解到职能

### 注意事项

- 本地与远端均无 `cli/v0.1.0-alpha.2`、`cli/v0.1.0-alpha.3` tag；最新 CLI tag 为 `cli/v0.1.0-alpha.1`（2026-11-06）。ROADMAP 记「0.1.0-alpha.2 已发（tag `cli/v0.1.0-alpha.2`）」、AGENTS 记「0.1.0-alpha.2 已发」，与 tag 实际不符
- CHANGELOG [0.0.2] 记有 CI 工作流 `.github/workflows/cli.yml`，当前 `.github/workflows/` 下只有 `deploy-docs.yml` 与 `deploy-studio.yml`

---

## Provider（`src/provider/`）

> 位置：`src/provider/`
> 技术栈：Go（`go.mod` 声明 go 1.23.0；`net/http`、`log/slog`）
> 最新版本：0.1.2（`internal/version/version.go` 的 `Version = "0.1.2"`；CHANGELOG [0.1.2] 2026-12-12）

### 版本历史

| 版本 | 日期 | 内容 |
|------|------|------|
| 0.1.2 | 2026-12-12 | 身份客户端超时 5s → 15s，修冷启动首个 `/me` 的 502 |
| 0.1.1 | 2026-12-12 | 修容器启动：`WORKDIR /app` + 预建可写 `data`、镜像补 `ca-certificates`（首次上线 0.1.0 因 `/data` 权限与证书缺失起不来） |
| 0.1.0 | 2026-12-12 | `GET /health` → `GET /healthz`；新增 `GET /me` 接入 `qtcloud-auth`（`QTADMIN_API_BASE_URL` 派生 `/qtcloud-auth`，经 `quanttide-auth-toolkit` 回查）；go 指令 1.23.0 → 1.26.4 |
| 0.0.1 | 2026-06-18 | Go 重构（Python FastAPI → Go）：`GET /health`、配置管理、`log/slog` 日志、`internal/store`（FileStore，S3 预留）、统一错误响应；各领域 handler（human / connect / business） |

### 当前状态

- 服务骨架：config / store / health / 日志 / 优雅关闭；领域 handler 与模型已于 `403381f`（2026-08-11）拆分至各产品线仓库 `examples/`
- 代码文件 7 个（不含测试）：`cmd/server/main.go`、`internal/api/{handler.go, response.go}`、`internal/config/config.go`、`internal/store/{store.go, filestore.go}`、`internal/version/version.go`
- HTTP 端点：`GET /healthz`（公开，200 + `ok\n`）与 `GET /me`（透传 `Authorization` 回查 `qtcloud-auth/userinfo`，无头 401、上游故障 502）；环境变量前缀 `QTADMIN_`，兼容旧名 `ADDR` / `STORE_PATH`
- 对外入口：`https://api.quanttide.com/qtadmin/{healthz,me}`（共享网关分组 `qtcloud` 的两条 API 映射，仓外手工建，清单与 ApiId 记在 `manifests/README.md`）；FC 直连域名亦可，但对外一律用统一域名
- 测试：`go test ./...` 通过——`internal/config`、`internal/store` 两个包 11 个测试函数（config 6 + store 5）；`cmd/server`、`internal/api`、`internal/version` 无测试文件，2026-12-12 实测

### 规划进度

`src/provider/ROADMAP.md` 定维护态，仅版本对齐、不做功能扩展：

- 目标版本 `provider/v0.1.0`，就绪条件：CHANGELOG 补 [0.1.0] 条目、`version.go` 由发布工具更新——两项均未开始

### 注意事项

- 部署链路已于 2026-12-12 补齐（`.github/workflows/deploy-provider.yml` + `manifests/terraform/fc.tf`，照 qtclass 惯例：tag `provider/*` → 质量门禁 → 镜像双通道 → terraform apply）；首次上线为 `provider/v0.1.0`（实例起不来），`provider/v0.1.1` 通过验收。旧 CHANGELOG 记的 `provider.yml` 是 pre-commit 检查，不是部署流水线
- ROADMAP「路线」节仍列 Human / Connect / Business 域 API 为现有能力，与 `403381f` 后的骨架现状不一致

---

## Site（`src/site/`）

> 位置：`src/site/`
> 技术栈：React 19.2.6 + TypeScript ~6.0.2 + Vite 8.0.12 + ESLint 10（`package.json`，private）
> 最新版本：0.1.0（`package.json`；CHANGELOG [0.1.0] 2026-09-08）

### 版本历史

| 版本 | 日期 | 内容 |
|------|------|------|
| 0.1.0 | 2026-09-08 | 工程初始化（React 19 + TypeScript + Vite + ESLint，技术栈对齐 qtclass-site）；首页呈现定位与业务域 / 职能域架构分层 |

### 当前状态

- 源码 5 个文件：`src/{App.tsx, App.css, index.css, main.tsx, vite-env.d.ts}`；`App.tsx` 为单页，渲染「量潮管理后台 / 对内监控面板」与业务域、职能域两张卡片
- 脚本：`dev` / `build` / `lint` / `preview`；无 `test` 脚本，目录内无测试文件
- `npm run build` 通过（`tsc -b && vite build`，17 modules，产物 `dist/index.html` 0.51 kB + 两个 assets），2026-12-12 实测；`dist/` 在 `.gitignore` 中，未入库
- README 自述仍为「展示管理后台的定位与业务域 / 职能域架构分层」；`AGENTS.md` 记 `src/site/` 自述待修正

### 规划进度

`src/site/ROADMAP.md`：

- v0.1.0：已勾选 2/3——工程初始化、首页；未完成：部署链路（构建产物上传 OSS + CDN，对齐 deploy-site 模式）
- v0.2.0：未完成——首页内容契约化（卡片数据从本地 JSON 契约读取）

### 注意事项

- `.github/workflows/` 无 site 部署工作流，与 ROADMAP「部署链路」未完成一致

---

## Studio（`src/studio/`）

> 位置：`src/studio/`
> 技术栈：Flutter Web / Dart（本机 Flutter 3.44.9 stable；CI `deploy-studio.yml` 固定 3.44.8）
> 最新版本：0.2.0-alpha.1（`pubspec.yaml`；CHANGELOG 该条无日期；tag `studio/v0.2.0-alpha.1` 指向 `af7dcf2`，2026-08-11）

### 版本历史

| 版本 | 日期 | 内容 |
|------|------|------|
| 0.2.0-alpha.1 | CHANGELOG 无日期（tag 2026-08-11） | 评审闭环 MVP（任务分配、评审工作台、摩擦登记、角色页）；SharedPreferences 本地 JSON 持久化；标准草稿生成；移除领域包与死引用 |
| 0.1.3 | 2026-06-16 | 招聘计划模块（RecruitmentPlan + 屏幕 + 与 CLI 同源 recruitment.json） |
| 0.1.2 | 2026-05-09 | 分包续（导航、仪表盘拆包；FileSource 替代 BundleSource） |
| 0.1.1 | 2026-05-09 | 按领域分包（qtconsult / qtclass / think / org / data_sources） |
| 0.1.0 | 2026-05-09 | 路由迁移至 GoRouter；166 测试全覆盖 |

### 当前状态

- `lib/` 13 个 Dart 文件、1269 行，单项目结构无领域分包：`main.dart`、`router.dart`、`navigation.dart`、`theme.dart`、`store/{app_store.dart, store_scope.dart}`、`models/{task.dart, friction.dart, standard.dart}`、`screens/{tasks, reviews, frictions, roles}_screen.dart`
- 四屏现状：任务 / 评审 / 摩擦 / 角色，路由 id 为 `tasks` / `reviews` / `frictions` / `roles`（`doc/index.md`）
- 数据：`lib/store/app_store.dart` 用 `shared_preferences`（`^2.3.0`）读写本地 JSON
- 测试：`flutter test` 通过 24 项（`app_store_test` 9、`theme_test` 6、`router_test` 5、`nav_widgets_test` 4），2026-12-12 实测；`integration_test/app_test.dart` 4 个 `testWidgets` 本次未运行（需设备）
- 部署：`.github/workflows/deploy-studio.yml` 以 `studio/*` tag 触发，`flutter build web` 后上传 OSS 并刷新 CDN

### 规划进度

- `src/studio/` 无 ROADMAP.md
- 根 `ROADMAP.md`「现状」记 Studio 为「旧治理操作台实体，与监控面板定位不同物，去留未定」；「路线」中「四屏去留：待裁」未勾选
- `AGENTS.md` 与 `src/studio/AGENTS.md` 均记：去留未定，未获指令前不动代码

### 注意事项

- `src/studio/doc/index.md` 写「MVP 阶段无文件持久化，后续接入 FileSource」，与 `lib/store/app_store.dart` 已用 SharedPreferences 的实现不一致；同文件「目录结构」未列 `store/` 与 `screens/`
- CHANGELOG [0.2.0-alpha.1] 标题无日期，发布日期只能从 tag `studio/v0.2.0-alpha.1` 推出（2026-08-11）
- `deploy-studio.yml` 固定 Flutter 3.44.8，本机为 3.44.9

---

## 仓级未确认项

- 根 `tests/`（`test_human.py`、`conftest.py`）为 human 域集成测试，依赖构建 Provider 与 `src/cli/target/debug/qtadmin` 后启动服务；human 域已迁出本仓（README 领域去向表）。本次未运行，是否可跑未确认
- 根 `pyproject.toml` 版本 0.1.1 与根 CHANGELOG 最新已发布版本一致，[Unreleased] 中 CLI 0.1.0-alpha.3 等条目尚未发布
