# ROADMAP — qtadmin Provider

qtadmin Provider 处于维护态（Go）。领域 handler 已拆分迁移至各产品线仓库 examples/，本仓保留服务骨架（config/store/health）+ 身份转发（`/me` → `qtcloud-auth`）。

## 版本目标

| 版本载体 | 当前版本 | 目标版本 | 就绪条件 |
|:--------:|:--------:|:--------:|----------|
| `internal/version/version.go`、`CHANGELOG.md` | 0.1.0 | provider/v0.1.0 | 已达成（2026-12-12）：CHANGELOG 补 [0.1.0]，version.go 更新为 0.1.0 |

## 路线

维护态，仅版本对齐，不做功能扩展。

现有能力：`GET /healthz` 健康检查、配置管理、存储层（FileStore，S3 预留）、`GET /me` 身份转发（经 `quanttide-auth-toolkit` 回查 `qtcloud-auth/userinfo`）。Human / Connect / Business 域 API 已随拆壳迁出本仓，不再列为能力。
