//! 通用资产契约：把「什么是资产、从哪搬到哪」从代码移到配置。
//!
//! 与 `qtfounder asset` 的契约相比，这里不认死二十种资产、不认死 `context` / `archive`
//! 的名字与路径：角色、资产名、路径、布局、迁移边全从契约读。内置的第二大脑通用契约
//! 覆盖标准结构（`data/` + `docs/` + `apps/` + `packages/` + `examples/`），任一仓可用
//! `.quanttide/asset/contract.toml` 覆盖，也可用 `--rules` 直接指定。

use std::path::{Component, Path, PathBuf};

use serde::Deserialize;

pub const CONTRACT_ENV: &str = "QTADMIN_DOMAIN_ASSET_CONTRACT";
pub const CONTRACT_RELATIVE: &str = ".quanttide/asset/contract.toml";
const BUNDLED_ORIGIN: &str = "内置（第二大脑通用资产契约）";

/// 资产契约：`[[asset]]`、`[[relation]]` 与 `[maintain]` 三段。
#[derive(Debug, Clone, Deserialize, Default)]
pub struct Contract {
    /// 可选；写了就必须是 `asset`，用来挡住拿错契约的情况。
    #[serde(default)]
    pub domain: String,
    #[serde(default)]
    pub asset: Vec<Asset>,
    #[serde(default)]
    pub relation: Vec<Relation>,
    #[serde(default)]
    pub maintain: MaintainRules,
}

/// 资产：一个可维护的目录。角色只有 source / memory / exit，名字与路径完全自由。
#[derive(Debug, Clone, Deserialize, Default)]
pub struct Asset {
    pub name: String,
    #[serde(default)]
    pub label: String,
    /// `source`（入口）、`memory`（长期记忆）、`exit`（归档）。
    #[serde(default)]
    pub role: String,
    pub path: String,
    /// source：`domain-asset` / `asset-domain`；memory：`asset-domain` / `asset`。
    #[serde(default)]
    pub layout: String,
}

impl Asset {
    pub fn label(&self) -> &str {
        if self.label.is_empty() {
            &self.name
        } else {
            &self.label
        }
    }

    pub fn is_source(&self) -> bool {
        self.role == "source"
    }

    pub fn is_memory(&self) -> bool {
        self.role == "memory"
    }

    pub fn is_exit(&self) -> bool {
        self.role == "exit"
    }
}

/// 迁移边。`from` / `to` 可写角色名（source / memory / exit）或资产名。
#[derive(Debug, Clone, Deserialize, Default)]
pub struct Relation {
    pub kind: String,
    pub from: String,
    pub to: String,
    /// `flip`（交换前两段）或 `same`（保持原序）；缺省按 flip。
    #[serde(default)]
    pub transform: String,
}

impl Relation {
    pub fn transform(&self) -> &str {
        if self.transform.is_empty() {
            "flip"
        } else {
            &self.transform
        }
    }
}

/// 维护细节：当天文件是否留守、哪些文件名是骨架不算内容。
#[derive(Debug, Clone, Deserialize)]
pub struct MaintainRules {
    #[serde(default = "default_true")]
    pub keep_today: bool,
    #[serde(default = "default_scaffold")]
    pub scaffold: Vec<String>,
}

impl Default for MaintainRules {
    fn default() -> Self {
        Self {
            keep_today: true,
            scaffold: default_scaffold(),
        }
    }
}

fn default_true() -> bool {
    true
}

fn default_scaffold() -> Vec<String> {
    [
        "README.md",
        "CHANGELOG.md",
        "AGENTS.md",
        "CONTRIBUTING.md",
        "LICENSE",
        "myst.yml",
        ".gitignore",
    ]
    .iter()
    .map(|name| (*name).to_string())
    .collect()
}

impl Contract {
    /// `--rules` → 环境变量 → 自起点向上找 `.quanttide/asset/contract.toml` → 内置通用契约。
    /// 返回契约与来源说明；输出里要能看见这次到底按哪份契约在搬。
    pub fn load(rules: Option<&Path>, start: &Path) -> Result<(Self, String), String> {
        let (path, origin) = locate(rules, start)?;
        let (text, origin) = if path.as_os_str().is_empty() {
            (include_str!("default-contract.toml").to_string(), origin)
        } else {
            let text = std::fs::read_to_string(&path)
                .map_err(|error| format!("契约读不了 {}：{error}", path.display()))?;
            (text, origin)
        };
        Ok((Self::parse(&text, &origin)?, origin))
    }

    /// 解析并拦错：错契约宁可停手，不拿默认路径猜。
    pub fn parse(text: &str, origin: &str) -> Result<Self, String> {
        let contract: Self =
            toml::from_str(text).map_err(|error| format!("契约 {origin} 格式不对：{error}"))?;
        if !contract.domain.is_empty() && contract.domain.trim() != "asset" {
            return Err(format!(
                "契约 {origin} 的 domain 是「{}」，资产契约只认 asset",
                contract.domain
            ));
        }
        if contract.asset.is_empty() {
            return Err(format!("契约 {origin} 没有 [[asset]]"));
        }
        if contract.memory().is_empty() {
            return Err(format!("契约 {origin} 没有 role = \"memory\" 的资产"));
        }
        let sources: Vec<&Asset> = contract
            .asset
            .iter()
            .filter(|asset| asset.is_source())
            .collect();
        if sources.len() != 1 {
            return Err(format!(
                "契约 {origin} 有 {} 个 source 资产，maintain 只认恰好 1 个",
                sources.len()
            ));
        }
        let mut names = std::collections::HashSet::new();
        for asset in &contract.asset {
            if asset.name.trim().is_empty() {
                return Err(format!("契约 {origin} 有没写 name 的资产"));
            }
            if !names.insert(asset.name.as_str()) {
                return Err(format!("契约 {origin} 的资产名重复：{}", asset.name));
            }
            let path = Path::new(&asset.path);
            if path.as_os_str().is_empty()
                || path.is_absolute()
                || path
                    .components()
                    .any(|part| matches!(part, Component::ParentDir | Component::RootDir))
            {
                return Err(format!(
                    "契约 {origin} 的资产 {} 路径必须是仓内相对路径，实为「{}」",
                    asset.name, asset.path
                ));
            }
            let valid = match asset.role.as_str() {
                "source" | "exit" => {
                    matches!(asset.layout.as_str(), "domain-asset" | "asset-domain")
                }
                "memory" => matches!(asset.layout.as_str(), "asset-domain" | "asset"),
                _ => false,
            };
            if !valid {
                return Err(format!(
                    "契约 {origin} 的资产 {} 角色/布局不合规：role=「{}」layout=「{}」",
                    asset.name, asset.role, asset.layout
                ));
            }
        }
        for relation in &contract.relation {
            if relation.kind.is_empty()
                || !contract.endpoint_matches(&relation.from)
                || !contract.endpoint_matches(&relation.to)
            {
                return Err(format!(
                    "契约 {origin} 的关系写错了：{} -> {}（kind=「{}」）",
                    relation.from, relation.to, relation.kind
                ));
            }
            if !matches!(relation.transform(), "flip" | "same") {
                return Err(format!(
                    "契约 {origin} 的关系 {} -> {} transform 只认 flip / same，实为「{}」",
                    relation.from,
                    relation.to,
                    relation.transform()
                ));
            }
        }
        Ok(contract)
    }

    pub fn source(&self) -> Option<&Asset> {
        self.asset.iter().find(|asset| asset.is_source())
    }

    pub fn exit(&self) -> Option<&Asset> {
        self.asset.iter().find(|asset| asset.is_exit())
    }

    pub fn memory(&self) -> Vec<&Asset> {
        self.asset
            .iter()
            .filter(|asset| asset.is_memory())
            .collect()
    }

    /// 入口 → 长期记忆的迁移边。
    pub fn intake(&self) -> Result<&Relation, String> {
        let source = self
            .source()
            .ok_or_else(|| "契约缺少 source 资产".to_string())?;
        self.relation
            .iter()
            .find(|relation| {
                relation.kind == "intake"
                    && endpoint_matches(&relation.from, source)
                    && (relation.to == "memory"
                        || self
                            .memory()
                            .iter()
                            .any(|asset| endpoint_matches(&relation.to, asset)))
            })
            .ok_or_else(|| "契约缺少 source → memory 的 intake 关系".to_string())
    }

    fn endpoint_matches(&self, endpoint: &str) -> bool {
        self.asset
            .iter()
            .any(|asset| endpoint_matches(endpoint, asset))
    }
}

/// 关系端点既能写角色名也能写资产名——各仓契约习惯不同，两种都收。
fn endpoint_matches(endpoint: &str, asset: &Asset) -> bool {
    endpoint == asset.role || endpoint == asset.name
}

/// 找不到契约不算错：内置第二大脑通用契约，让新仓开箱可用。
fn locate(rules: Option<&Path>, start: &Path) -> Result<(PathBuf, String), String> {
    if let Some(given) = rules {
        if !given.is_file() {
            return Err(format!("--rules 指的文件不存在：{}", given.display()));
        }
        return Ok((given.to_path_buf(), format!("--rules {}", given.display())));
    }
    if let Some(value) = std::env::var_os(CONTRACT_ENV) {
        if !value.is_empty() {
            let path = PathBuf::from(value);
            if !path.is_file() {
                return Err(format!(
                    "环境变量 {CONTRACT_ENV} 指的文件不存在：{}",
                    path.display()
                ));
            }
            return Ok((path, format!("环境变量 {CONTRACT_ENV}")));
        }
    }
    let start = std::fs::canonicalize(start)
        .map_err(|error| format!("{} 走不到：{error}", start.display()))?;
    let mut dir = Some(start.as_path());
    while let Some(current) = dir {
        let candidate = current.join(CONTRACT_RELATIVE);
        if candidate.is_file() {
            return Ok((
                candidate,
                format!("{}（自 {} 向上定位）", CONTRACT_RELATIVE, start.display()),
            ));
        }
        dir = current.parent();
    }
    Ok((PathBuf::new(), BUNDLED_ORIGIN.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn bundled() -> Contract {
        Contract::parse(include_str!("default-contract.toml"), "内置").unwrap()
    }

    #[test]
    fn 内置契约覆盖第二大脑标准资产() {
        let contract = bundled();
        assert_eq!(contract.source().unwrap().name, "context");
        assert!(contract.exit().is_some());
        assert!(contract.memory().len() >= 12);
        assert!(contract.intake().is_ok());
    }

    #[test]
    fn 按规范路径向上找到仓内契约() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let contract_path = root.join(CONTRACT_RELATIVE);
        fs::create_dir_all(contract_path.parent().unwrap()).unwrap();
        fs::write(
            &contract_path,
            r#"
                [[asset]]
                name = "inbox"
                role = "source"
                path = "data/context/"
                layout = "domain-asset"
                [[asset]]
                name = "insight"
                role = "memory"
                path = "data/insight/"
                layout = "asset-domain"
                [[relation]]
                kind = "intake"
                from = "source"
                to = "memory"
            "#,
        )
        .unwrap();
        let start = root.join("data/context");
        fs::create_dir_all(&start).unwrap();

        let (contract, origin) = Contract::load(None, &start).unwrap();
        assert_eq!(contract.source().unwrap().name, "inbox");
        assert!(origin.contains(CONTRACT_RELATIVE));
    }

    #[test]
    fn 资产名路径布局全可换() {
        let text = r#"
            domain = "asset"
            [[asset]]
            name = "inbox"
            role = "source"
            path = "notes/inbox/"
            layout = "domain-asset"
            [[asset]]
            name = "wisdom"
            role = "memory"
            path = "knowledge/wisdom/"
            layout = "asset-domain"
            [[relation]]
            kind = "intake"
            from = "source"
            to = "memory"
            transform = "flip"
        "#;
        let contract = Contract::parse(text, "测试").unwrap();
        assert_eq!(contract.source().unwrap().path, "notes/inbox/");
        assert_eq!(contract.memory()[0].name, "wisdom");
    }

    #[test]
    fn 错契约宁可停手() {
        let text = r#"
            [[asset]]
            name = "context"
            role = "source"
            path = "../outside"
            layout = "domain-asset"
            [[asset]]
            name = "insight"
            role = "memory"
            path = "data/insight/"
            layout = "asset-domain"
        "#;
        assert!(Contract::parse(text, "测试")
            .unwrap_err()
            .contains("相对路径"));
    }

    #[test]
    fn 关系端点认角色也认资产名() {
        let text = r#"
            [[asset]]
            name = "inbox"
            role = "source"
            path = "data/context/"
            layout = "domain-asset"
            [[asset]]
            name = "insight"
            role = "memory"
            path = "data/insight/"
            layout = "asset-domain"
            [[relation]]
            kind = "intake"
            from = "inbox"
            to = "insight"
        "#;
        let contract = Contract::parse(text, "测试").unwrap();
        assert_eq!(contract.intake().unwrap().transform(), "flip");
    }
}
