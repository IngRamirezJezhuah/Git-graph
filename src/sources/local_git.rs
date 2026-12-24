/*====================================
 *           ᯓᡣ𐭩Djxs4n.ᐟ⊹ 
 *           GITHUB GRAPH
 *   API DE LA GRAFICA DE GITHUB
 *      src/sources/github_api.rs
 * ===================================*/

use crate::model::{CommitRow, CommitSource};
use anyhow::Result;
use chrono::{DateTime, Utc};
use std::path::PathBuf;
use std::process::Command;

pub fn read_local_commits(repo_paths: &[PathBuf]) -> Result<Vec<CommitRow>> {
    let mut commits = Vec::new();

    for path in repo_paths {
        let output = Command::new("git")
            .arg("-C")
            .arg(path)
            .args(["log", "-n", "50", "--pretty=format:%H%x1f%cI%x1f%s"])
            .output();

        let Ok(out) = output else {
            eprintln!("Aviso: no se pudo ejecutar git en {:?}", path);
            continue;
        };

        if !out.status.success() {
            eprintln!("Aviso: {:?} no parece un repositorio git valido", path);
            continue;
        }

        let repo_name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("local-repo")
            .to_string();

        let stdout = String::from_utf8_lossy(&out.stdout);
        for line in stdout.lines() {
            let parts: Vec<&str> = line.split('\x1f').collect();
            if parts.len() < 3 {
                continue;
            }
            if let Ok(dt) = DateTime::parse_from_rfc3339(parts[1]) {
                commits.push(CommitRow {
                    sha: parts[0].to_string(),
                    repo: repo_name.clone(),
                    date: dt.with_timezone(&Utc),
                    message: parts[2].to_string(),
                    source: CommitSource::Local,
                });
            }
        }
    }

    Ok(commits)
}
