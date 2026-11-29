//! 资产维护：把入口整理成「领域 / 资产」，再按契约搬到长期记忆仓。
//!
//! 从 `qtfounder asset maintain` 泛化而来：算法不变，资产名、路径、布局与迁移边
//! 全部读契约，因此同一个命令能服务于第二大脑里结构不同、资产表不同的仓。
//! `--check` 只校验，`--dry-run` 预览，缺省移动；不覆盖、不提交、不改指针。

use std::fs;
use std::path::{Path, PathBuf};

use clap::Args;
use serde_json::json;
use walkdir::WalkDir;

use super::contract::{Asset, Contract};

#[derive(Args, Debug)]
pub struct MaintainArgs {
    /// 起点；从这里向上定位含契约 source 路径的仓根（起点本身含就直接用），缺省当前目录
    #[arg(long, default_value = ".")]
    pub root: PathBuf,
    /// 契约文件；缺省走环境变量、向上找 .quanttide/asset/contract.toml、内置通用契约
    #[arg(long)]
    pub rules: Option<PathBuf>,
    /// 只整理与校验，不移动；有待移动内容时退出码 1
    #[arg(long)]
    pub check: bool,
    /// 预览要移动的文件，不落盘
    #[arg(long)]
    pub dry_run: bool,
    /// 输出 JSON
    #[arg(long)]
    pub json: bool,
}

#[derive(Debug, Default)]
pub struct Plan {
    pub moves: Vec<Step>,
    pub conflicts: Vec<String>,
    pub unclassified: Vec<String>,
    pub today: Vec<String>,
}

#[derive(Debug)]
pub struct Step {
    pub from: PathBuf,
    pub to: PathBuf,
    pub asset: String,
    pub asset_label: String,
    pub domain: String,
}

pub fn run(args: &MaintainArgs) -> Result<i32, String> {
    let (contract, origin) = Contract::load(args.rules.as_deref(), &args.root)?;
    let (root, upward) = estate_root(&contract, &args.root)?;
    let plan = plan(&contract, &root)?;
    let nested = nested_assets(&contract, &root);
    let moving = !args.check && !args.dry_run;
    if moving {
        execute(&plan)?;
    }

    if args.json {
        print_json(args, &root, upward, &origin, &plan, &nested, moving);
    } else {
        print_text(args, &root, upward, &origin, &plan, &nested, moving);
    }

    let issues = !plan.conflicts.is_empty() || !plan.unclassified.is_empty() || !nested.is_empty();
    let pending = args.check && !plan.moves.is_empty();
    Ok(if issues || pending { 1 } else { 0 })
}

/// 仓根：从 `start` 沿祖先目录向上，找第一个直接含契约 source 资产路径的目录。
/// 刻意不问 git：子模块的 git toplevel 往往不是资产根，用 git 会认错家。
/// 找不到必须报错——「路径指错了」和「真没东西可搬」不能混成同一种输出。
pub(super) fn estate_root(contract: &Contract, start: &Path) -> Result<(PathBuf, bool), String> {
    let source = contract
        .source()
        .ok_or_else(|| "契约缺少 source 资产".to_string())?;
    let start =
        fs::canonicalize(start).map_err(|error| format!("{} 走不到：{error}", start.display()))?;
    let mut searched = Vec::new();
    let mut dir = Some(start.as_path());
    while let Some(current) = dir {
        searched.push(current.display().to_string());
        if current.join(&source.path).is_dir() {
            return Ok((current.to_path_buf(), current != start));
        }
        dir = current.parent();
    }
    Err(format!(
        "找不到 {}：自 {} 向上 {} 级目录都查过（{}）；--root 指到直接包含它的仓根",
        source.path,
        start.display(),
        searched.len(),
        searched.join(" ")
    ))
}

/// 扫入口，算出要移动的文件。只算，不动。
pub fn plan(contract: &Contract, root: &Path) -> Result<Plan, String> {
    plan_on(contract, root, &today())
}

/// 指定「今天」的日期，供测试固定时间。
pub fn plan_on(contract: &Contract, root: &Path, today: &str) -> Result<Plan, String> {
    let source = contract
        .source()
        .ok_or_else(|| "契约缺少 source 资产".to_string())?;
    contract.intake()?; // 关系必须存在；transform 的有效性契约解析时已校验
    let memories = contract.memory();
    let scaffold = &contract.maintain.scaffold;
    let source_dir = root.join(&source.path);
    if !source_dir.is_dir() {
        return Err(format!(
            "{} 下没有 {}——root 定位错了",
            root.display(),
            source.path
        ));
    }

    let mut plan = Plan::default();
    for entry in WalkDir::new(&source_dir).into_iter().filter_map(Result::ok) {
        if !entry.file_type().is_file() {
            continue;
        }
        let path = entry.path();
        let rel = path.strip_prefix(&source_dir).unwrap_or(path);
        if rel.components().any(|part| part.as_os_str() == ".git") {
            continue;
        }
        let segments = segments(rel);
        // 入口根与领域根的 README/CHANGELOG 等是骨架，不是待搬内容。
        if segments.len() < 3 {
            if let Some(last) = segments.last() {
                if scaffold.iter().any(|name| name == last) {
                    continue;
                }
            }
        }
        let Some((domain, asset, rest)) = classify(&segments, &memories) else {
            plan.unclassified.push(rel.display().to_string());
            continue;
        };
        if rest.len() == 1 && scaffold.iter().any(|name| name == &rest[0]) {
            plan.unclassified.push(rel.display().to_string());
            continue;
        }
        if contract.maintain.keep_today && is_today(&rest, today) {
            plan.today.push(rel.display().to_string());
            continue;
        }

        let mut target = root.join(&asset.path);
        if !domain.is_empty() {
            target.push(&domain);
        }
        for part in &rest {
            target.push(part);
        }
        let conflict = if target.exists() {
            Some("目标已存在")
        } else if target.starts_with(&source_dir) {
            Some("目标仍在入口下")
        } else {
            None
        };
        if let Some(reason) = conflict {
            plan.conflicts.push(format!(
                "{} -> {}（{reason}）",
                rel.display(),
                target.display()
            ));
            continue;
        }
        plan.moves.push(Step {
            from: path.to_path_buf(),
            to: target,
            asset: asset.name.clone(),
            asset_label: asset.label().to_string(),
            domain,
        });
    }

    Ok(plan)
}

/// 前两段是「领域 / 资产」还是「资产 / 领域」都认；`asset` 布局的资产直接在第一层。
/// 目标统一落成 `资产路径 / 领域 / 余下`：`flip` 交换前两段，`same` 对 asset-first
/// 的入口也是同一结果；`asset` 布局不带领域层。
fn classify<'a>(
    segments: &[String],
    memories: &'a [&'a Asset],
) -> Option<(String, &'a Asset, Vec<String>)> {
    if segments.is_empty() {
        return None;
    }
    let first = memory_named(memories, &segments[0]);
    let second = if segments.len() > 1 {
        memory_named(memories, &segments[1])
    } else {
        None
    };
    if first.map(|asset| asset.layout.as_str()) == Some("asset") {
        return Some((String::new(), first?, segments[1..].to_vec()));
    }
    match (first, second) {
        // 资产名直接落在入口根、但该资产要有领域层：归不了位，交给 unclassified。
        (Some(_), None) if segments.len() < 2 => None,
        (Some(asset), None) => Some((segments[1].clone(), asset, segments[2..].to_vec())),
        (None, Some(asset)) => {
            if asset.layout == "asset" {
                let mut rest = vec![segments[0].clone()];
                rest.extend_from_slice(&segments[2..]);
                Some((String::new(), asset, rest))
            } else {
                Some((segments[0].clone(), asset, segments[2..].to_vec()))
            }
        }
        _ => None,
    }
}

fn memory_named<'a>(memories: &'a [&'a Asset], name: &str) -> Option<&'a Asset> {
    memories.iter().copied().find(|asset| asset.name == name)
}

fn segments(rel: &Path) -> Vec<String> {
    rel.components()
        .filter_map(|part| part.as_os_str().to_str().map(str::to_string))
        .collect()
}

fn execute(plan: &Plan) -> Result<(), String> {
    for step in &plan.moves {
        move_file(&step.from, &step.to)?;
    }
    Ok(())
}

/// `rest` 是单个今天的日期文件时留在入口——当天还要继续录入。
fn is_today(rest: &[String], today: &str) -> bool {
    rest.len() == 1 && rest[0].trim_end_matches(".md") == today
}

/// 今天的日期，`YYYY-MM-DD`（UTC）。不引依赖，用 Unix 纪元天数换算。
fn today() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    civil_from_days((secs / 86_400) as i64)
}

/// Hinnant 的 `civil_from_days`：纪元天数 → 年月日。
fn civil_from_days(days: i64) -> String {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if month <= 2 {
        yoe + era * 400 + 1
    } else {
        yoe + era * 400
    };
    format!("{year:04}-{month:02}-{day:02}")
}

fn move_file(from: &Path, to: &Path) -> Result<(), String> {
    if let Some(parent) = to.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("建不了目录 {}：{error}", parent.display()))?;
    }
    if fs::rename(from, to).is_ok() {
        return Ok(());
    }
    fs::copy(from, to)
        .map_err(|error| format!("搬不动 {} -> {}：{error}", from.display(), to.display()))?;
    fs::remove_file(from).map_err(|error| format!("删不掉 {}：{error}", from.display()))?;
    Ok(())
}

/// 长期记忆的顶层应当是领域；顶层出现资产名，说明还没做二次整理。
fn nested_assets(contract: &Contract, root: &Path) -> Vec<String> {
    let memories = contract.memory();
    let names: Vec<&str> = memories.iter().map(|asset| asset.name.as_str()).collect();
    let mut nested = Vec::new();
    for asset in memories
        .iter()
        .filter(|asset| asset.layout == "asset-domain")
    {
        let dir = root.join(&asset.path);
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let is_dir = entry.file_type().map(|kind| kind.is_dir()).unwrap_or(false);
            let Some(name) = entry.file_name().to_str().map(str::to_string) else {
                continue;
            };
            if is_dir && names.contains(&name.as_str()) {
                nested.push(format!("{}{}/ 是资产名，不是领域", asset.path, name));
            }
        }
    }
    nested
}

fn root_line(root: &Path, upward: bool, start: &Path) {
    if upward {
        println!("根：{}（自 {} 向上定位）", root.display(), start.display());
    } else {
        println!("根：{}", root.display());
    }
}

fn print_text(
    args: &MaintainArgs,
    root: &Path,
    upward: bool,
    origin: &str,
    plan: &Plan,
    nested: &[String],
    moving: bool,
) {
    root_line(root, upward, &args.root);
    println!("契约：{origin}");
    if args.dry_run {
        println!("预览，不落盘");
    }
    if args.check {
        println!("只整理与校验，不移动");
    }

    let label = if moving { "已移动" } else { "待移动" };
    println!("{label} {}", plan.moves.len());
    for step in &plan.moves {
        println!("  {} -> {}", step.from.display(), step.to.display());
    }

    println!("当天不移动 {}", plan.today.len());
    for path in &plan.today {
        println!("  {path}");
    }

    println!("目标已存在 {}", plan.conflicts.len());
    for conflict in &plan.conflicts {
        println!("  {conflict}");
    }

    println!("无法归位 {}", plan.unclassified.len());
    for path in &plan.unclassified {
        println!("  {path}");
    }

    println!("目标布局异常 {}", nested.len());
    for line in nested {
        println!("  {line}");
    }
}

fn print_json(
    args: &MaintainArgs,
    root: &Path,
    upward: bool,
    origin: &str,
    plan: &Plan,
    nested: &[String],
    moving: bool,
) {
    let steps: Vec<serde_json::Value> = plan
        .moves
        .iter()
        .map(|step| {
            json!({
                "from": step.from.display().to_string(),
                "to": step.to.display().to_string(),
                "asset": step.asset,
                "asset_label": step.asset_label,
                "domain": step.domain,
            })
        })
        .collect();
    println!(
        "{}",
        serde_json::to_string_pretty(&json!({
            "root": root.display().to_string(),
            "start": args.root.display().to_string(),
            "root_located_upward": upward,
            "contract": origin,
            "moved": moving,
            "dry_run": args.dry_run,
            "check": args.check,
            "steps": steps,
            "today": plan.today,
            "conflicts": plan.conflicts,
            "unclassified": plan.unclassified,
            "nested": nested,
        }))
        .unwrap_or_else(|_| "{}".to_string())
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_CONTRACT: &str = r#"
        domain = "asset"
        [[asset]]
        name = "inbox"
        role = "source"
        path = "data/context/"
        layout = "domain-asset"
        [[asset]]
        name = "archive"
        role = "exit"
        path = "data/archive/"
        layout = "domain-asset"
        [[asset]]
        name = "insight"
        role = "memory"
        path = "data/insight/"
        layout = "asset-domain"
        [[asset]]
        name = "journal"
        role = "memory"
        path = "data/journal/"
        layout = "asset-domain"
        [[asset]]
        name = "wisdom"
        role = "memory"
        path = "data/wisdom/"
        layout = "asset"
        [[relation]]
        kind = "intake"
        from = "source"
        to = "memory"
        transform = "flip"
    "#;

    fn contract() -> Contract {
        Contract::parse(TEST_CONTRACT, "测试").unwrap()
    }

    fn fixture() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        for path in [
            "data/context/life/insight",
            "data/context/insight/life",
            "data/context/life/wisdom",
            "data/context/wisdom",
            "data/context/default",
            "data/context/life/journal",
        ] {
            fs::create_dir_all(root.join(path)).unwrap();
        }
        for (path, body) in [
            ("data/context/life/insight/a.md", "甲"),
            ("data/context/insight/life/b.md", "乙"),
            ("data/context/life/wisdom/c.md", "丙"),
            ("data/context/wisdom/d.md", "丁"),
            ("data/context/default/README.md", "说明"),
            ("data/context/life/journal/2026-10-27.md", "戊"),
        ] {
            fs::write(root.join(path), body).unwrap();
        }
        dir
    }

    #[test]
    fn 领域在前资产在前与无领域布局都认() {
        let dir = fixture();
        let plan = plan_on(&contract(), dir.path(), "2026-10-29").unwrap();
        let targets: Vec<String> = plan
            .moves
            .iter()
            .map(|step| step.to.display().to_string())
            .collect();
        for expected in [
            "data/insight/life/a.md",
            "data/insight/life/b.md",
            "data/wisdom/life/c.md",
            "data/wisdom/d.md",
            "data/journal/life/2026-10-27.md",
        ] {
            assert!(
                targets.iter().any(|path| path.ends_with(expected)),
                "缺 {expected}：{targets:?}"
            );
        }
        assert!(plan.unclassified.is_empty(), "{:?}", plan.unclassified);
    }

    #[test]
    fn 默认移动且不覆盖() {
        let dir = fixture();
        let plan = plan_on(&contract(), dir.path(), "2026-10-29").unwrap();
        execute(&plan).unwrap();
        assert!(dir.path().join("data/insight/life/a.md").exists());
        assert!(!dir.path().join("data/context/life/insight/a.md").exists());
    }

    #[test]
    fn 目标已存在时报冲突() {
        let dir = fixture();
        fs::create_dir_all(dir.path().join("data/insight/life")).unwrap();
        fs::write(dir.path().join("data/insight/life/a.md"), "旧").unwrap();
        let plan = plan_on(&contract(), dir.path(), "2026-10-29").unwrap();
        assert!(plan.conflicts.iter().any(|line| line.contains("a.md")));
    }

    #[test]
    fn 当天的日志不移动() {
        let dir = fixture();
        fs::write(
            dir.path().join("data/context/life/journal/2026-10-29.md"),
            "今",
        )
        .unwrap();
        let plan = plan_on(&contract(), dir.path(), "2026-10-29").unwrap();
        assert!(plan
            .today
            .iter()
            .any(|path| path.ends_with("2026-10-29.md")));
        assert!(!plan
            .moves
            .iter()
            .any(|step| step.to.ends_with("2026-10-29.md")));
    }

    #[test]
    fn 起点在子目录时向上定位仓根() {
        let dir = fixture();
        let start = dir.path().join("data/context/default");
        let (root, upward) = estate_root(&contract(), &start).unwrap();
        assert_eq!(root, dir.path().canonicalize().unwrap());
        assert!(upward);
    }

    #[test]
    fn 找不到入口时报错而不是空计划() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir_all(dir.path().join("sub")).unwrap();
        let error = estate_root(&contract(), &dir.path().join("sub")).unwrap_err();
        assert!(error.contains("找不到"));
        assert!(error.contains("--root"));
    }

    #[test]
    fn 入口根的资产名缺领域层时归为无法归位() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir_all(dir.path().join("data/context")).unwrap();
        fs::write(dir.path().join("data/context/insight.md"), "单段").unwrap();
        let plan = plan_on(&contract(), dir.path(), "2026-10-29").unwrap();
        assert!(plan
            .unclassified
            .iter()
            .any(|path| path.ends_with("insight.md")));
        assert!(plan.moves.is_empty());
    }

    #[test]
    fn 日期换算对得上() {
        assert_eq!(civil_from_days(0), "1970-01-01");
        assert_eq!(civil_from_days(19_723), "2024-01-01");
    }
}
