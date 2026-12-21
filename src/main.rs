mod config;
mod model;

use anyhow::Result;
use clap::Parser;
use config::{Cli, Command};

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Command::Generate {
            token,
            user,
            local_repos,
            out,
            exclude_private,
            ci,
        } => {
            println!(
                "Generate listo -> out={:?}, ci={}, exclude_private={}, repos_locales={}, user={:?}, token_presente={}",
                out,
                ci,
                exclude_private,
                local_repos.len(),
                user,
                token.is_some()
                );
        }
        Command::Tui {token, local_repos } => {
            println!(
                "TUI Lista -> repos_locales={}, token_presente={}",
                local_repos.len(),
                token.is_some()
                );
        }
    }
    Ok(())
}
