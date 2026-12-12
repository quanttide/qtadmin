# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/zh-CN/1.0.0/).

## [Unreleased]

### 修复

- API 参考的越级链接：`asset-maintain.md` 的设计正本与路线图各少走一级（`../../../../../docs/dev-guide/cli.md`、`../../../ROADMAP.md`）；`api-references/README.md` 的路线图链接由仓根 ROADMAP.md 改指 `src/cli/ROADMAP.md`

### Added
- CLI `domain asset maintain`：把 `qtfounder asset maintain` 泛化为第二大脑通用资产维护（资产名/路径/布局/迁移边读契约，内置第二大脑通用契约，各仓可覆盖），版本升 0.1.0-alpha.3；命令面与边界见 `src/cli/docs/api-references/domain/asset-maintain.md`
- 指标清单立节，首个指标选定：**线上端点可用性**（GET 靶单六站、200 为过、HTTP 探测为水源、验收方式=线上复核）；首跑抓出 www 死链（S3 无 TLS）——当日建 CDN 实例 + 改 CNAME 修复，基线二跑 **6 过 0 挂**；qtclass/healthz 404 单列为遗留
- 定位分工明文：围绕 journal / profile 等范畴与资产做指标展示（只读主仓库 `data/` 数据层），**禁止移入本仓**——README / AGENTS / CONTRIBUTING 同步
- 收 cli API 设计草稿：`docs/dev-guide/cli.md`（entity / domain / adapter / category 四命令，以第二大脑结构为基准、以名词为主），自语境仓库平移
- CLI 新结构定线：ROADMAP 围绕四命令重写（替换旧「版本收敛/分化」路线），版本起点定为 **0.1.0-alpha.1**（tag `cli/v0.1.0-alpha.1`）；README / AGENTS 状态句由「待决策」同步为「新结构已定」

### Removed
- 过时信息全仓清理（以 AGENTS 监控面板定位为准）：根 README 旧定位句与领域去向死引用、ROADMAP 重写（限制创始人与评审闭环/质量飞轮/系统权威路线移除）、site 标语与简介、studio README 与 doc/index 旧定位及已失效的 recruitment.json 陈述、CONTRIBUTING 的 asset 死命令、examples 幽灵清单、docs/user-guide 五个已迁领域指南与旧架构文、api-reference/provider.yaml 旧 API 契约（1639 行，代码仅 /health）、provider README 幽灵认证节与个人路径

### Changed
- AGENTS.md 按新定位重写：qtadmin = 对内监控面板，以数据指标与验收方式为准——四分边界（对外→qttech、制度身份→主体仓、领域运营→产品线、指标与验收→本仓）；数据活水源先于界面（仪表盘前车之鉴）；清理失效引用（cli asset 模块、docs/handbook、实验→工程化管线、不存在的 ROADMAP 必读）

### Feat

- 评审闭环 MVP：任务分配（角色槽位绑定评审人）、评审工作台（通过/打回留痕）、摩擦登记（复盘四问）、角色槽位配置四个治理页面
- 移除写作占位页，导航按执行/制度分组

### Test

- AppStore 评审闭环测试：提交/通过/打回/重开状态流转、角色槽位覆盖

### Refactor

- provider 拆壳：领域 handler 与模型拆分迁移至各产品线仓库 `examples/`（human→qtcloud-human、connect→qtcloud-connect、course→qtcloud-course、asset→qtcloud-asset、data→qtdata、consult→qtconsult），保留服务骨架（config/store/health/日志/优雅关闭）
- CLI 模块全部迁出：connect→`qtcloud-connect/src/cli`、knowl→`qtcloud-knowl/src/cli`（Rust 重构合并）、human→`qtcloud-human/src/cli`、business→`qtcloud-business/src/cli`、asset→`qtcloud-asset/examples/asset-cli`（参考实现）；qtadmin CLI 现为空壳（无命令），整体去留待决策

## [0.1.1] - 2026-06-28

### Added

- `contract.yaml`：scope→子目录映射，`release status` 按 scope 分组检查版本一致性
- provider: `internal/version/version.go` 嵌入式版本号
- `pyproject.toml`：项目元数据（name/version/requires-python）

### Fixed

- studio CHANGELOG 格式：`## v0.1.3` → `## [0.1.3]`，符合 Keep a Changelog 规范
- `.gitignore` 补充 `examples/*/target/`

## [0.1.0] - 2026-05-09

### Studio

独立发布 `v0.1.0`，详见 [src/studio/CHANGELOG.md](src/studio/CHANGELOG.md)。

## [0.0.9] - 2026-05-09

### Studio

独立发布 `v0.0.7`，详见 [src/studio/CHANGELOG.md](src/studio/CHANGELOG.md)。

## [0.0.8] - 2026-05-08

### Studio

独立发布 `v0.0.6`，详见 [src/studio/CHANGELOG.md](src/studio/CHANGELOG.md)。

## [0.0.7] - 2026-05-08

### Added

- `docs/dev/pmd.md`：问题管理文档（业务问题 + 技术问题双维度记录）
- `.agents/skills/`：技能系统（从 quanttide-platform 同步）

### Changed

- `src/studio/` 租户(Tenant) → Workspace工作空间(Workspace) 全量重命名
  - `TenantType` → `WorkspaceType`，`TenantInfo` → `WorkspaceInfo`，`TenantSwitcher` → `WorkspaceSwitcher`
  - 所有相关字段/参数/变量同步更新
- `src/studio/` 文档、Dart 代码标识符、JSON fixture 键全量替换

### Fixed

- `src/studio/` 修复数据加载完成前侧边栏空 `workspaces` 列表导致的 `RangeError`
- `src/studio/` 修复 web 平台 fixture 加载（改用 HTTP asset loader）
- `src/studio/` 修复 Aliyun OSS 部署配置

### Docs

- `ROADMAP.md`：项目路线规划文档

### Studio

独立发布 `v0.0.6`，详见 [src/studio/CHANGELOG.md](src/studio/CHANGELOG.md)。

## [0.0.6] - 2026-05-08

### Added

- `docs/add/qtclass.md`：量潮课堂架构设计文档（课程域/组织域分离）
- `docs/drd/dashboard.md`：仪表盘数据模型 schema
- `docs/drd/qtclass.md`：量潮课堂数据模型 schema
- `docs/drd/thinking.md`：思考页面数据模型 schema

### Changed

- `src/studio/` 全景图→仪表盘全面重命名（`panorama` → `dashboard`）
  - 侧边栏导航项"全景图"→"仪表盘"
  - 数据模型 `PanoramaData` → `DashboardData`，路由类型 `panorama` → `dashboard`
  - 所有 import、变量名、fixture 文件同步更新
- `src/studio/` 量潮课堂从通用业务详情页改为独立页面（`pageType: classroom`）
  - 新增 `QtClassScreen`：四个组成部分（校企合作/实训基地/内部教学/一对一）卡片展示
- `src/studio/` 思考页面数据抽取为 fixture 驱动
  - 新增 `ThinkingData` 模型 + `thinking.json` fixture
  - `ThinkingScreen` 从硬编码改为接收数据参数
- `src/studio/` 版本发布 v0.0.5
- `docs/drd/metadata.md`：路由表更新（`dashboard`/`classroom` 新增，`thinking` 数据源补充）

### Studio

独立发布 `v0.0.5`，详见 [src/studio/CHANGELOG.md](src/studio/CHANGELOG.md)。

## [0.0.5] - 2026-05-08

### Added

- `assets/fixtures/metadata.json`：根注册表（Workspace工作空间清单 + 段定义）
- `NavSidebar` 独立组件，封装侧边栏全部布局逻辑
- `docs/drd/` 数据规范目录：metadata.json + qtconsult.json schema
- `docs/dev/README.md`：主仓库开发文档边界说明

### Changed

- `src/studio/` 导航重构：
  - 根 metadata + 每Workspace工作空间 metadata 两层分离，分隔线规则从 Dart 代码移到 JSON
  - `_NavItem`/`_NavIcon`/`_WorkspaceSwitcher` 从 `main.dart` 私有类提取为公开组件
  - `lib/widgets/` → `lib/views/`
  - `_buildSidebar` 替换为 `NavSidebar`，新增Workspace工作空间无需改 Dart 代码
- `src/studio/CHANGELOG.md`：独立维护 Studio 版本日志
- 文档结构重组：
  - `docs/dev/studio.md` → `src/studio/doc/index.md`（Studio 实现文档归入子模块）
  - `docs/add/qtconsult.md` → `src/studio/doc/screens/qtconsult.md`（降级为屏幕实现）
  - `docs/add/multi-workspace.md` 删除
  - `docs/drd/` 新增数据规范，与实现文档分离
  - `docs/myst.yml` 同步更新目录结构


## [0.0.4] - 2026-05-06

### Added

- `docs/`: 咨询业务线全套文档
  - BRD：信息-策略断层业务需求说明书
  - PRD：双栏联动设计 + 三层交互原则
  - IXD：信息看板+策略看板页面布局
  - ADD：咨询模块数据模型与架构设计文档
- `src/studio/`: 量潮咨询详情页（QtConsultScreen）
  - 双栏联动面板：信息看板（发现/沟通） + 策略看板（诉求/策略/决策链路）
  - 发现→策略强制联动：高风险发现自动追加审视记录
  - 完整 CRUD 交互（添加/确认/驳回/删除发现，标记审视）
  - 数据抽离至 `assets/qtconsult.json`
  - ADD 架构设计文档
- `examples/prototype/qtconsult.html`：咨询原型（本地存储 + 完整交互）

### Changed

- `src/studio/` 导航重构：`_workspaces` 改为实例字段，支持动态页面加载
- `src/studio/pubspec.yaml` 注册 `qtconsult.json` asset

### Studio

独立发布 `v0.0.3`，详见 [src/studio/CHANGELOG.md](src/studio/CHANGELOG.md)。

## [0.0.3] - 2026-05-06

### Added

- `src/studio/`: 多Workspace工作空间架构
  - 量潮创始人：全景图 + 思考（认知演进报告）+ 写作（占位）
  - 量潮科技：全景图 + 量潮数据/课堂/咨询/云
  - Workspace工作空间切换器（PopupMenuButton），支持一键切换
  - 思考页面（ThinkingScreen）：认知建构与思维演进分析报告
- `examples/default/`：日志文本分析工具及报告
- `scripts/record-studio-linux.sh`：自动录屏脚本（ffmpeg + xdotool）
- `assets/videos/studio.mp4`：客户端演示视频（Git LFS 管理）
- `.gitattributes`：Git LFS 跟踪 `assets/videos/**`

### Changed

- Git LFS 管理大文件
- Flutter 依赖升级

## [0.0.2] - 2026-05-06

### Added

- `src/studio/`: 全景图今日看板（Flutter 实现）
  - 全景图主页面（业务线决策卡片 + 职能线指标卡片）
  - 业务线详情页（量潮数据/课堂/咨询/云）
  - 决策卡片交互（批准/驳回/附条件）
  - 响应式布局（桌面多列 / 移动端单列+折叠）
  - 数据抽离至 `assets/panorama.json`，支持热更新
- `scripts/run-studio-linux.sh`：Linux 编译运行脚本

### Changed

- 全平台应用名统一为 `qtadmin_studio` / 量潮管理后台
- Flutter 依赖升级至最新兼容版本
- 导航栏重构为自定义侧边栏（全景图 + 4 业务线）

## [0.0.1] - 2026-04-30

### Added

- `src/provider/`: 基于 FastAPI + uv 的空后端项目骨架
- `tests/cli/`: CLI 集成测试目录

### Removed

- `src/provider/` 历史代码：薪资模块、员工 CRUD、数据库、旧测试
- `src/studio/lib/screens/` 和 `src/studio/lib/models/`（旧 Flutter UI）
- `examples/` 和 `tests/` 中的零散实验脚本
- 根目录 `pyproject.toml`（CLI 由 `src/cli/pyproject.toml` 独立管理）
- `src/provider/` 的 PDM 构建配置，替换为 uv

### Moved

- 薪资计算代码 → `qtcloud-hr/examples/salary/`
- 资产契约 UI 代码 → `qtcloud-asset/`
- `src/cli/integrated_tests/` → `tests/cli/`

### Fixed
