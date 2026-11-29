# domain asset maintain —— 第二大脑通用资产维护 API

把入口目录里的草稿整理成「领域 / 资产」，按资产契约搬到长期记忆仓。
从 `qtfounder asset maintain` 泛化：算法相同，事实源由某个主体仓的资产表换成可替换的契约，
同一个命令可以服务第二大脑里结构不同、资产集不同的仓。

状态：0.1.0-alpha.3 已接数据源（本地文件系统 + TOML 契约），不再只挂骨架。

## 命令

```bash
qtadmin domain asset maintain --dry-run   # 预览，不落盘
qtadmin domain asset maintain --check     # 只整理与校验；有待搬内容退出码 1
qtadmin domain asset maintain             # 移动
qtadmin domain asset maintain --json      # 机器读
```

| 参数 | 说明 |
|------|------|
| `--root <PATH>` | 起点（缺省 `.`）。从起点沿祖先向上，找第一个直接含契约 source 路径的目录；起点本身含就直接用。走不到或找不到都报错退出，不返回空计划 |
| `--rules <FILE>` | 显式指定契约文件；缺省查找顺序：环境变量 → 向上找 `.quanttide/asset-contract.toml` → 内置第二大脑通用契约 |
| `--check` | 只整理与校验，不移动；有待搬内容时退出码 1 |
| `--dry-run` | 预览，不落盘 |
| `--json` | 输出结构化结果 |

## 数据对象

| 对象 | 来源 | 去向 | 说明 |
|------|------|------|------|
| 入口（source） | 契约 `role = "source"` 的 `path` | — | 缺省 `data/context/`，按「领域 / 资产」两级组织 |
| 长期记忆（memory） | 契约 `role = "memory"` 的资产列表 | 各自的 `path` | 缺省覆盖第二大脑标准 18 类资产；名字与路径全可配 |
| 归档（exit） | 契约 `role = "exit"` | — | 契约里有即可，本命令不执行归档迁移 |
| 迁移边（relation） | `[[relation]]` 的 `intake` | 资产路径 | `from` / `to` 可写角色名或资产名；`transform` = `flip` / `same` |
| 维护规则 | `[maintain]` | — | `keep_today` 当天文件留守；`scaffold` 骨架文件清单 |

## 布局与目标

入口里 `<领域>/<资产>/<余下>` 与 `<资产>/<领域>/<余下>` 都认；`layout = "asset"` 的记忆资产
还认 `<资产>/<余下>`（不带领域层）。目标统一落成：

```text
<资产路径>/<领域>/<余下>
# asset 布局：<资产路径>/<余下>
```

默认内置契约下：

```text
data/context/qtadmin/insight/foo.md  → data/insight/qtadmin/foo.md
data/context/qtadmin/platform/bar.md → apps/qtadmin/bar.md
data/context/default/journal/2026-11-28.md → data/journal/default/2026-11-28.md
```

## 契约查找

1. `--rules <FILE>`：必须存在，否则报错。
2. 环境变量 `QTADMIN_DOMAIN_ASSET_CONTRACT`：必须存在，否则报错。
3. 自 `--root` 起点向上找 `.quanttide/asset-contract.toml`：各仓自己的资产表放这里。
4. 内置 `src/domain/asset/default-contract.toml`：第二大脑标准结构的公约数，新仓开箱可用。

输出里 `契约：` 一行会写明这次用的是哪份契约，JSON 里是 `contract` 字段。

## 契约形状

```toml
domain = "asset"

[[asset]]
name = "inbox"            # 资产名 = 入口目录名，可改
role = "source"           # source / memory / exit
path = "data/context/"    # 仓内相对路径
layout = "domain-asset"   # source：domain-asset / asset-domain

[[asset]]
name = "wisdom"
role = "memory"
path = "knowledge/wisdom/"
layout = "asset-domain"   # memory：asset-domain / asset

[[relation]]
kind = "intake"
from = "source"           # 角色名或资产名
to = "memory"
transform = "flip"

[maintain]
keep_today = true
scaffold = ["README.md", "AGENTS.md"]
```

资产路径不允许绝对或越出仓根（`..`），角色 / 布局组合不合规时停手报错，不猜。

## 输出与退出码

文本输出六段：根（含是否向上定位）、契约、已移动 / 待移动、当天不移动、目标已存在、
无法归位、目标布局异常。JSON 字段：`root` / `start` / `root_located_upward` / `contract` /
`moved` / `dry_run` / `check` / `steps` / `today` / `conflicts` / `unclassified` / `nested`。

| 退出码 | 含义 |
|--------|------|
| 0 | 无问题；`--dry-run` 常走这一档 |
| 1 | 有冲突、无法归位、目标布局异常，或 `--check` 发现待搬内容；参数 / 契约错误也是 1 |

## API 承诺

- **只移动文件**：不提交、不推、不改子模块指针；提交与指针更新另行执行。
- **不覆盖**：目标已存在就报「目标已存在」，不写旧文件。
- **当天留守**：文件名等于今天（UTC）时留在入口，隔天再搬；`keep_today = false` 可关。
- **不推断语义**：只按契约里的资产名与路径归位，不读文件内容、不判资产边界。
- **找不到就报错**：起点 / 契约路径有误与「真的没东西可搬」是两种输出。

## 相关

- 泛化来源：`qtfounder asset maintain`（`defaults/quanttide-founder/apps/qtfounder/src/cli`）
- 设计正本：[`docs/dev-guide/cli.md`](../../../../docs/dev-guide/cli.md)
- 路线：[`src/cli/ROADMAP.md`](../../../../ROADMAP.md)
