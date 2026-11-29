//! `qtadmin domain asset`：第二大脑通用资产维护。
//!
//! 从 `qtfounder asset maintain` 泛化：算法照搬，事实源从「某个仓的二十种资产」
//! 换成可替换的资产契约。契约未指定时用内置的第二大脑通用契约，任何标准结构的仓
//! 直接可用；布局或资产表不同的仓写一份 `.quanttide/asset/contract.toml` 即可。

pub mod contract;
pub mod maintain;

use clap::{Args, Subcommand};

#[derive(Args, Debug)]
pub struct AssetArgs {
    #[command(subcommand)]
    pub command: AssetCommand,
}

#[derive(Subcommand, Debug)]
pub enum AssetCommand {
    /// 整理入口并搬到长期记忆仓（契约驱动，适用于整个第二大脑）
    Maintain(maintain::MaintainArgs),
}

pub fn run(args: &AssetArgs) -> Result<i32, String> {
    match &args.command {
        AssetCommand::Maintain(command) => maintain::run(command),
    }
}
