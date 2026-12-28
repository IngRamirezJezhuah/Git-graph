mod config;
mod model;
mod export;
mod merge;
mod sources;

use anyhow::{ Context, Result};
use clap::Parser;
use config::{Cli, Command};

#[tokio::main]
async fn main() -> Result<()> {
    let _ = dotenvy::dotenv();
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
            let token = token.context(
                "falta token de github, pasa token <PAT> o define la variable GITHUB_TOKEN",
            )?;

            let gh = sources::github_api::fetch_github_stats(
                &token,
                user.as_deref(),
                exclude_private,
            )
                .await?;
            let local_commits = if !ci && !local_repos.is_empty() {
                sources::local_git::read_local_commits(&local_repos)?
            }else {
                Vec::new()
            };

            let payload = merge::build_payload(gh.profile, gh.heatmap, gh.commits, local_commits);
            export::json::write_stats_json(&payload, &out)?;
            export::svg::write_all_svgs(&payload, &out)?;

            println!(
                "JSON y SVGs generados en {:?} -> usuario={}, contribuciones={}, commits={}",
                out,
                payload.profile.login,
                payload.profile.total_commits,
                payload.commits.len()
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
