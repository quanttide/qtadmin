# 命令行 API 设计

qtadmin CLI 以第二大脑的结构为基准做命令面，以它为数据源，命名以名词为主。

## 命令

| 命令 | 挂什么 | 下一级 |
|------|--------|--------|
| `entity` | 主体 | founder / company / alliance / academy |
| `domain` | 领域 | `data/`；`domain asset maintain` |
| `adapter` | 适配 | `feishu/` |
| `category` | 范畴 | 结构待定 |
| `activity` | 活动 | qtclass 等；enroll 属活动、不挂 entity |

`domain asset maintain` 按契约维护资产目录：资产名、路径、布局、迁移边全读契约，仓里没写就走内置的第二大脑通用契约（标准 `data/` + `docs/` + `apps/` + `packages/` + `examples/` 结构），所以同一个命令服务结构不同的仓。支持 `--check` / `--dry-run` / `--json`，目标已存在时不覆盖、当天文件留守。

## 边界

各命令的命令面、数据对象与边界的逐条 API 参考，随实现放在代码仓里，不在本站展开。
