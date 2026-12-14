# Go 服务端关键设计决策

> 本文记录 qtadmin provider（`src/provider/`，Go）的关键设计取舍与踩坑结论，按现状（0.1.2，2026-12-12）写；端点与环境变量、版本记录不在本文重复。

## 1. 定位：服务骨架 + 身份转发

本服务只有两个端点：`GET /healthz` 与 `GET /me`。领域 handler 已拆分迁出到各产品线仓库的 `examples/`（human / connect / course / asset / data / consult），本仓不回收。

留下的是两块不属于任何单一领域的东西：

| 能力 | 为什么留在本仓 |
|------|----------------|
| 进程骨架（配置、存储抽象、日志、优雅关闭） | 未来恢复任何领域都复用同一套装配 |
| 身份核对与转发（`/me` → `qtcloud-auth`） | 跨领域共用，不属于某一产品线 |

恢复领域服务的方式：从对应 `examples/` 引入 handler 与 model，在 `buildRouter` 里挂一行路由，不动骨架。

## 2. 目录与依赖方向

| 路径 | 放什么 |
|------|--------|
| `cmd/server/` | 进程入口、路由组装（`buildRouter`）、日志与优雅关闭 |
| `internal/api/` | HTTP 处理器（`/me`）与统一响应出口（`WriteJSON` / `WriteError`） |
| `internal/config/` | 默认值 → `CONFIG_PATH` JSON → 环境变量，三层覆盖；上游基址派生 `AuthBase()` |
| `internal/store/` | `Store` 接口与 `file` 驱动；`s3` 只保留分支，未实现 |
| `internal/version/` | 当前版本常量，发布时由发布工具更新 |

依赖单向：`cmd/server` → `api` / `config` / `store`；`api` 只接收注入进来的 `*identity.Client`，不自己读配置、不自己建客户端。跨层直连不做——`internal/api` 里不读环境变量，`cmd/server` 里不拼 JSON 响应。

## 3. 路由组装与可测性

路由单独抽成 `buildRouter(cfg *config.Config) *http.ServeMux`，`main` 只负责加载配置、建 store、起停服务。

这样测试不需要拉起 `main`（不用信号处理、不写日志、不需要 store）：

```go
cfg := &config.Config{APIBaseURL: mockUpstream.URL}
srv := httptest.NewServer(buildRouter(cfg))
```

路由用 Go 1.22+ 的方法 + 路径模式（`"GET /healthz"`），方法写进 pattern，不另写方法判断。

## 4. 健康检查：`/healthz` 返回纯文本

- **公开、不校验身份**：探测发生在登录之前，鉴权会把它变成死锁。
- **不碰 store**：健康检查只回答"进程还在不在"，存储故障由业务端点自己报。
- **固定返回 `200` + `ok\n`**：探测只看状态码与固定 body，不解析 JSON。
- 2026-12-12 由 `GET /healthz` 改为 `GET /healthz`（与 qtclass provider 对齐），同时删掉旧 JSON handler——同一服务不保留两个健康端点。
- 容器里端口固定 `8080`，而服务内建默认监听 `:8000`，部署时必须显式注入 `QTADMIN_ADDR=:8080`；否则探不到端口，实例永远不健康。

## 5. 身份：只回查，不在本地判定

- **唯一上游是 `qtcloud-auth`**。`AuthBase()` = `APIBaseURL` 去尾斜杠 + `/qtcloud-auth`，改基址只改一处（生产、测试各一个值，不必维护第二个变量）。
- **不验签、不维护用户表、不缓存**：一律经 `quanttide-auth-toolkit` 的 `pkg/identity` 回查 `/userinfo`。撤销要即时生效，缓存会制造"撤销后还能用"的窗口；不缓存同时覆盖网页登录 JWT 与 `qtpat_` 长期令牌（后者没有签名可验，回查是唯一路径）。
- **客户端超时 15 秒**：toolkit 默认 5 秒。容器冷启动时首次 TLS 握手到身份云就可能吃掉它，表现为冷启动后第一个 `/me` 返回 502（2026-12-12 首次上线实测）。`identity.Client.HTTPClient` 注入 15 秒；暖机后请求仍在毫秒级。
- **错误口径**：失败一律不放行，按凭据状态细分。

| 情形 | 状态 | `error.code` |
|------|------|--------------|
| 未带或无效令牌 | 401 | `authorization_required` |
| 令牌已撤销 | 401 | `token_revoked` |
| 令牌已过期 | 401 | `token_expired` |
| 身份云不可用 | 502 | `auth_upstream_unavailable` |

响应体统一为 `{"error":{"code":"...","message":"..."}}`，由 `internal/api/response.go` 一个出口产出，不各写一套。

明确没做的事：业务接口自身验签、公钥 / JWKS 缓存、管理员名单本地化。当前唯一受保护端点 `/me` 直接把判定交给身份云；将来若出现需要本地验签的高频只读接口，再单独决策，不在壳里预埋。

## 6. 配置三层

覆盖顺序：内建默认值 → `CONFIG_PATH` 指向的 JSON → 环境变量。环境变量统一 `QTADMIN_` 前缀，并兼容旧名（`ADDR` / `STORE_PATH` / `STORE_DRIVER` / `LOG_LEVEL` / `LOG_FORMAT`），新名优先。

| 变量 | 默认值 | 说明 |
|------|--------|------|
| `QTADMIN_ADDR` | `:8000` | 监听地址 |
| `QTADMIN_API_BASE_URL` | `https://api.quanttide.com` | 身份云上游由它派生 |
| `QTADMIN_STORE_DRIVER` | `file` | `file` / `s3` |
| `QTADMIN_STORE_PATH` | `data` | 相对路径按进程 cwd 解析 |
| `QTADMIN_LOG_LEVEL` / `QTADMIN_LOG_FORMAT` | `info` / `text` | — |

环境变量只在 `internal/config` 读取，其它包一律用 `*config.Config`。

## 7. 存储：接口先行，驱动按需

`Store` 接口为 `List` / `Get` / `Create` / `Update` / `Delete` / `Close`，当前只有 `file` 驱动：一个集合一个 JSON 文件，内容为 `{"records": {...}}`，进程内 `sync.RWMutex` 保护。

`s3` 分支直接返回"未实现"错误，不静默降级成本地文件——配置写错时要立刻暴露，不能悄悄把生产数据落到容器磁盘。

默认路径是相对 cwd 的 `data`，所以容器必须给它一个可写目录：`WORKDIR /app` 并预建 `/app/data`。0.1.0 首次上线就栽在这里——非 root 用户在 `/` 下建 `/data` 得到 permission denied，实例起来即退出（FC 侧报 `CAExited`）；0.1.1 修复。

## 8. 日志与优雅关闭

- `log/slog`，格式 `text` / `json` 可切，级别 `debug` / `info` / `warn` / `error`。
- 每请求两条：进入时记录方法与路径，结束时补耗时。
- 收到 `SIGINT` / `SIGTERM` 后停止接新请求，给 10 秒超时让在途请求收尾。

## 9. 构建与部署

- **工具链 go 1.26.4**：由 `quanttide-auth-toolkit/packages/go v0.1.0-alpha.2` 的 go 指令决定，不是本仓自己选的。升级依赖前先确认本地 / CI 工具链够新。
- **版本号**由 `internal/version` 承载，发布工具更新；版本号与是否发布归用户，预发布同样推 tag（`provider/v*`）。
- **多阶段镜像**：构建阶段 `golang:1.26-alpine`，`CGO_ENABLED=0`、`-trimpath -ldflags="-s -w"`；运行阶段 `alpine:3.20`，只带二进制。
- **必须装 `ca-certificates`**：服务出网访问 `qtcloud-auth`（https），alpine 基础镜像不自带根证书，缺了只在运行时暴露 `x509: certificate signed by unknown authority`。
- **非 root 运行**：`app` 用户 + `/app` 归属 app，配合第 7 节的存储目录。
- **`GOPRIVATE=github.com/quanttide/*`**：私有 toolkit 走 git 直连。代理与 sumdb 对新 tag 有收录延迟，命中 404 时代理不会回退 direct，构建会卡在下载阶段；private 让两处都绕开，完整性仍由 `go.sum` 校验。`GOPROXY` 默认 `https://goproxy.cn,direct`。
- **部署形态**：阿里云函数计算 FC 3.0（custom-container）。推 `provider/*` tag 触发流水线：先 `go vet` + `go test`（质量门禁），再构建镜像推 ACR，最后 Terraform apply。FC 侧注入 `QTADMIN_ADDR=:8080` 与 `QTADMIN_API_BASE_URL`，HTTP 触发器匿名、方法白名单。
- **上线记录**：0.1.0 首次部署建成函数与触发器但实例启动即退出（存储目录权限）；0.1.1 修权限并补 CA 证书；0.1.2 修冷启动首次 `/me` 的 502。0.1.0 不撤回，留作首次上线记录。

## 10. 明确未做

| 项 | 现状 | 触发条件 |
|----|------|----------|
| `s3` 存储驱动 | 只有分支，返回未实现 | 有持久化需求且确定用对象存储时 |
| 领域 handler 恢复 | 全部在各自产品线 `examples/` | 产品线决定收回时，从 examples 引入并挂路由 |
| 本地验签 / 身份缓存 | 不做 | 出现高频受保护端点、回查成为瓶颈时 |
| 第二个健康端点 | 不做（只保留 `/healthz`） | 无 |
