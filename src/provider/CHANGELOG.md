# CHANGELOG

## [Unreleased]

### Docs

- 开发指南新增 Go 服务端设计决策（`docs/dev-guide/go.md`）：定位与边界、路由组装与可测性、`/healthz` 口径、身份回查与错误映射、配置三层、存储抽象、构建与部署踩坑；已登记进 MyST 目录

## [0.1.2] - 2026-12-12

### Fixed

- 冷启动窗口里 `/me` 返回 502 `auth_upstream_unavailable`：`quanttide-auth-toolkit` 的默认 HTTP 客户端超时 5 秒，容器刚拉起时首次 TLS 握手到身份云就可能耗尽它。改为注入 15 秒超时的客户端（`identity.Client.HTTPClient`），暖机后请求仍在毫秒级

## [0.1.1] - 2026-12-12

### Fixed

- 容器内起不来：`store: create dir: mkdir /data: permission denied` —— 镜像里 cwd 是 `/`、进程以非 root 的 `app` 用户运行，而 store 默认路径是相对 cwd 的 `data`。Dockerfile 改为 `WORKDIR /app` + 预建 `/app/data` 并 chown 给 app 用户
- 镜像补 `ca-certificates`：本服务出网访问 `qtcloud-auth`（https），alpine 基础镜像不自带根证书，缺了会在运行时才暴露 `x509: certificate signed by unknown authority`

### Note

- `0.1.0` 是首次部署尝试：FC 函数与触发器已建成，但镜像内实例启动即退出（上述 store 权限），接口 412 `CAExited`。修复后以 `0.1.1` 重发，`0.1.0` 不撤回、留作首次上线记录

## [0.1.0] - 2026-12-12

### Added

- `GET /me`：透传上游 `qtcloud-auth/userinfo` 返回当前登录人账号信息；无 `Authorization` 返回 401，身份云故障返 502
- 身份云接入：`internal/config` 新增 `APIBaseURL`（`QTADMIN_API_BASE_URL`，默认 `https://api.quanttide.com`）与 `AuthBase()`（`<base>/qtcloud-auth`），经 `quanttide-auth-toolkit` 的 `pkg/identity` 回查

### Changed

- 健康检查路径 `GET /health` → `GET /healthz`，返回 200 + 纯文本 `ok\n`（公开、不校验身份）；同时删除旧的 JSON 健康检查 handler
- `cmd/server` 路由抽出为 `buildRouter(cfg)`，启动日志输出身份云基址
- `go.mod`：go 指令 1.23.0 → 1.26.4（`quanttide-auth-toolkit/packages/go v0.1.0-alpha.2` 要求），新增该依赖

### Tests

- `cmd/server/main_test.go`：mock 身份云上游——`/healthz` 返 200 且 body 为 `ok\n`；`/me` 无 `Authorization` 返 401；带 `Bearer` 时透传上游并返 200

## [0.0.1] - 2026-06-18

Go 重构版本，Python FastAPI → Go 全量迁移。

### Added

- `GET /health` 健康检查端点
- `ADDR` 环境变量支持端口配置
- 配置管理：JSON 文件 + 环境变量覆盖
- 日志：`log/slog`，支持 text/json 格式和级别配置
- 存储层：`internal/store` — Store 接口 + FileStore（本地 JSON 文件），S3 预留
- 统一错误响应：`{"error": {"code": "...", "message": "..."}}`
- CI: `.github/workflows/provider.yml`（build + vet + test）

#### Human 域

- 员工管理：GET/POST/PUT/DELETE `/api/v1/employees`
- 部门管理：GET/POST/PUT/DELETE `/api/v1/departments`
- 岗位管理：GET/POST/PUT/DELETE `/api/v1/positions`

#### Connect 域

- 通知历史：GET `/api/v1/connect/notifications`
- 分类规则：GET/POST/PUT/DELETE `/api/v1/connect/rules`

#### Business 域

- 咨询项目 CRUD：`/api/v1/qtconsult/projects`
- 课程管理 + 排课 + 报名：`/api/v1/qtclass/courses`
- 云资源管理：`/api/v1/qtcloud/resources`
- 数据集管理：`/api/v1/qtdata/datasets`
- 简历导入：`/api/v1/qtrecurit/resumes`
- 面试创建：`/api/v1/qtrecurit/interviews`

### Tests

- 集成测试 8 组（httptest 启动完整 server，覆盖全部域）
- 单元测试覆盖：JWT、Config、Store、Model（共 12 个模型）
- Python 端到端测试（`tests/test_human.py`，17 个测试）

### Infrastructure

- 预提交 hook：CLI 变更触发 `cargo build + test`
- OpenAPI 契约：`docs/api-reference/provider.yaml`
- 用户指南：`docs/user-guide/`
