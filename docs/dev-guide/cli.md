# 命令行API设计

qtadmin entity，domain，adapter，category，activity 五个命令

qtadmin entity founder/company/alliance/academy

qtadmin domain data/ etc

qtadmin domain asset maintain：第二大脑通用资产维护——从 `qtfounder asset maintain` 泛化，资产名/路径/布局/迁移边全读契约（缺省内置第二大脑通用契约，各仓可写 `.quanttide/asset/contract.toml` 覆盖），同一个命令服务整个第二大脑。命令面、数据对象与边界见 [`src/cli/docs/api-references/domain/asset-maintain.md`](../../src/cli/docs/api-references/domain/asset-maintain.md)。

qtadmin adapter feishu/ etc

qtadmin activity qtclass 等——招生等活动，enroll 属活动不属主体，不挂 entity

以社区第二大脑的结构为基准做 API，以它为数据源。以名词为主。

API 参考按命令面展开：`src/cli/docs/api-references/`（逐命令的命令面、数据对象、边界与状态）。


