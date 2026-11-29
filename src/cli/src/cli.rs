use clap::{Parser, Subcommand};

use crate::domain::asset;

/// qtadmin CLI——第二大脑结构的名词 API。
///
/// 五个二级子命令按第二大脑结构组织（设计正本 `docs/dev-guide/cli.md`），
/// 每级下按现有结构再挂下一级；以名词为主，叶子先显性化、数据源后接。
#[derive(Parser)]
#[command(
    name = "qtadmin",
    version,
    about = "QuantTide Admin CLI——第二大脑结构的名词 API"
)]
pub struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// 主体
    Entity {
        #[command(subcommand)]
        subject: EntityCommand,
    },
    /// 领域
    Domain {
        #[command(subcommand)]
        subject: DomainCommand,
    },
    /// 适配
    Adapter {
        #[command(subcommand)]
        subject: AdapterCommand,
    },
    /// 范畴（结构待定）
    Category,
    /// 活动（招生等活动，enroll 属活动不属主体）
    Activity {
        #[command(subcommand)]
        subject: ActivityCommand,
    },
}

#[derive(Subcommand)]
enum ActivityCommand {
    /// 量潮课堂招生活动（docs/intro/activity/qtclass.md）
    Qtclass,
}

#[derive(Subcommand)]
enum EntityCommand {
    /// 创始人主体
    Founder,
    /// 公司
    Company,
    /// 联盟
    Alliance,
    /// 学院
    Academy,
}

#[derive(Subcommand)]
enum DomainCommand {
    /// 资产（第二大脑通用资产维护，契约驱动）
    Asset(asset::AssetArgs),
    /// 数据（data/）
    Data,
}

#[derive(Subcommand)]
enum AdapterCommand {
    /// 飞书（feishu/）
    Feishu,
}

pub fn run() -> i32 {
    let cli = Cli::parse();
    match cli.command {
        Command::Entity { subject } => {
            let name = match subject {
                EntityCommand::Founder => "founder",
                EntityCommand::Company => "company",
                EntityCommand::Alliance => "alliance",
                EntityCommand::Academy => "academy",
            };
            skeleton(&format!("entity/{name}"));
            0
        }
        Command::Domain { subject } => match subject {
            DomainCommand::Asset(args) => match asset::run(&args) {
                Ok(code) => code,
                Err(error) => {
                    eprintln!("{error}");
                    1
                }
            },
            DomainCommand::Data => {
                skeleton("domain/data");
                0
            }
        },
        Command::Adapter { subject } => {
            let name = match subject {
                AdapterCommand::Feishu => "feishu",
            };
            skeleton(&format!("adapter/{name}"));
            0
        }
        Command::Category => {
            println!(
                "category：范畴结构待定（{} 骨架）",
                env!("CARGO_PKG_VERSION")
            );
            0
        }
        Command::Activity { subject } => {
            let name = match subject {
                ActivityCommand::Qtclass => "qtclass",
            };
            skeleton(&format!("activity/{name}"));
            0
        }
    }
}

/// 骨架叶子诚实标注：结构已挂、数据源未接，不演戏。
fn skeleton(path: &str) {
    println!(
        "{path}：结构已挂，数据源未接（{} 骨架）",
        env!("CARGO_PKG_VERSION")
    );
}
