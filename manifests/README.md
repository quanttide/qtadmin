# manifests

部署清单。

## terraform

基础设施即代码。用于管理云资源。

```bash
cd terraform
terraform init
terraform plan
terraform apply
```

provider 的 FC 函数、RAM 角色与 HTTP 触发器在 `terraform/fc.tf`；发布走 `.github/workflows/deploy-provider.yml`（tag `provider/*` 触发）。

## API 网关（仓外，控制台手工）

`api.quanttide.com` 是共享网关（分组 `qtcloud`，GroupId `34c138c4bec1405d942a57d9bb5ede37`），路由不在本仓 IaC 内——与 qtclass 同（其 `manifests/terraform/README.md` 写明「不含 API 网关」，在控制台配置并记录）。

新增 provider 路由时：在控制台建 API → 发布到 `RELEASE` → 回填下表。

| API 名 | 方法 | 路径 | 后端 |
|---|---|---|---|
| `qtadmin-healthz` | GET | `/qtadmin/healthz` | FC `qtadmin-prod` 的 `/healthz` |
| `qtadmin-me` | GET | `/qtadmin/me` | FC `qtadmin-prod` 的 `/me`（透传 `Authorization`） |

- ApiId：`qtadmin-healthz` = `76f953dfc4cc47f899ad2b26c9a10318`；`qtadmin-me` = `26fed12dde4740ff94154f5bb620cfb0`（2026-12-12 建）
- 后端地址取 FC 触发器公网域名：`aliyun fc list-triggers --function-name qtadmin-prod --region cn-hangzhou` 的 `urlInternet`。触发器域名随重建变化，建完就回填这一节
- 坑：`CreateApi` 只传 `--RequestParameters` 与 `--ServiceParameters` 会报 `InvalidServiceParametersMap: Parameters must be fully mapped`，必须同时传 `--ServiceParametersMap`（`[{"ServiceParameterName":"Authorization","RequestParameterName":"Authorization"}]`）；`/me` 少了这层，`Authorization` 不会透传到后端，身份判定必然 401
