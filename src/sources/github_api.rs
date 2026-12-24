/*====================================
 *           ᯓᡣ𐭩Djxs4n.ᐟ⊹ 
 *           GITHUB GRAPH
 *   API DE LA GRAFICA DE GITHUB
 *      src/sources/github_api.rs
 * ===================================*/
use crate::model::{CommitRow, CommitSource, HeatmapDay, ProfileSummary};
use anyhow::{Context, Result, bail};
use chrono::{DateTime,NaiveDate, Utc};
use reqwest::Client;
use serde::Deserialize;
use serde_json::json;

pub struct GitHubData {
    pub profile: ProfileSummary,
    //Vec<> <>
    pub heatmap: Vec<HeatmapDay>,
    pub commits: Vec<CommitRow>,
}

const USER_FIELDS: &str = r#"
    login
    name 
    followers { totalCount }
    publicRepos: repositories(privacy: PUBLIC, ownerAffiliations: OWNER) { totalCount }
    privateRepos: repositories(privacy: PRIVATE, ownerAffiliations: OWNER) { totalCount }
    contributionsCollection {
        contributionCalendar {
         totalContributions
            weeks {
                contributionDays {
                    date 
                    contributionCount 
                    contributionLevel 
                }
            }
        }
    }
    repositories(first:20, orderBy: { field: PUSHED_AT, direction: DESC }, ownerAffiliations: OWNER) {
        nodes {
            nameWithOwner 
            isPrivate
            defaultBranchRef {
                target {
                  ... on Commit {
                      history(first: 10){
                          nodes {
                            oid 
                            committedDate
                            messageHeadline
                         }
                      }
                   }
                }
            }
        }
    }
"#;

pub async fn fetch_github_stats( 
    token: &str,
    user: Option<&str>,
    exclude_private: bool,
    ) -> Result<GitHubData>  {
    let client = Client::builder()
        .user_agent("git-graph/0.1")
        .build()
        .context("no se pudo contruir el cliente http")?;

    let body  =match user {
        Some(login) => {
            let query = format!("query($login: String!) {{ user(login: $login) {{ {USER_FIELDS} }} }}");
            json!({ "query": query, "variables": {"login": login } })
        }
        None => {
            let query = format!("query {{ viewer {{ {USER_FIELDS} }} }}");
            json!({ "query": query })
        }
    };

    let resp = client
        .post("https://api.github.com/graphql")
        .bearer_auth(token)
        .json(&body)
        .send()
        .await 
        .context("Error conectando co gitHub GraphQl API")?;

    if !resp.status().is_success() {
        let status = resp.status();
        let text = resp.text().await.unwrap_or_default();
        bail!("GitHub API respondio {status}: {text}");
    }

    let parsed: GraphQlResponse = resp 
        .json()
        .await 
        .context("No se pudo parsear la respuesta json de GitHub")?;

    if let Some(errors) = parsed.errors
        && !errors.is_empty()
    {
        let msgs: Vec<String> = errors.into_iter().map(|e| e.message).collect();
        bail!("Errores GraphQl de GitHub: {}", msgs.join("; "));
    }

    let data = parsed.data.context("respuesta sin campo 'data'")?;
    let g_user = data
        .user
        .or(data.viewer)
        .context("No se ecnontro el usuario ni el viewer en Github")?;

    let mut heatmap = Vec::new();
    for week in g_user.contributions_collection.contribution_calendar.weeks {
        for day in week.contribution_days {
            let date = NaiveDate::parse_from_str(&day.date, "%Y-%m-%d")
                .with_context(|| format!("fecha invalida en heatmap: {}", day.date))?;
            heatmap.push(HeatmapDay {
                date,
                count: day.contribution_count,
                level: map_level(&day.contribution_level),
            });
        }
    }

    let mut commits = Vec::new();
    for repo in g_user.repositories.nodes.into_iter().flatten().flatten() {
        if exclude_private && repo.is_private {
            continue;
        }
        let Some(branch) = repo.default_branch_ref else {
            continue;
        };
        let Some(target) = branch.target else {
            continue;
        };
        let Some(history) = target.history else {
            continue;
        };
        for c in history.nodes.into_iter().flatten().flatten() {
            // coso de chrono que admnistra las fechas 
            let date = DateTime::parse_from_rfc3339(&c.committed_date)
                .map(|dt| dt.with_timezone(&Utc))
                .with_context(|| format!("fechas de commit invalida: {}", c.committed_date))?;
            commits.push(CommitRow {
                sha: c.oid,
                repo: repo.name_with_owner.clone(),
                date,
                message: c.message_headline,
                source: CommitSource::Api,
            });
        }
        
    }

    let profile = ProfileSummary {
        login: g_user.login,
        name: g_user.name,
        total_commits: g_user
            .contributions_collection
            .contribution_calendar
            .total_contributions,
        public_repos: g_user.public_repos.total_count,
        private_repos: if exclude_private {
            0
        } else {
            g_user.private_repos.total_count
        },
        followers: g_user.followers.total_count,
    };

    Ok(GitHubData {
        profile,
        heatmap,
        commits,
    })
}

fn map_level(level: &str) -> u8 {
    match level {
        "FIRST_QUARTILE" => 1,
        "SECOND_QUARTILE" => 2,
        "THIRD_QUARTILE" => 3,
        "FOURTH_QUARTILE" => 4,
        _ => 0,
    }
}

#[derive(Deserialize)]
struct GraphQlResponse {
    data: Option<GraphQlData>,
    errors: Option<Vec<GraphQlError>>,
}

#[derive(Deserialize)]
struct GraphQlError {
    message: String,
}

#[derive(Deserialize)]
struct GraphQlData {
    user: Option<GraphQlUser>,
    viewer: Option<GraphQlUser>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct GraphQlUser {
    login: String,
    name: Option<String>,
    followers: CountNode,
    public_repos: CountNode,
    private_repos: CountNode,
    contributions_collection: ContributionsCollection,
    repositories: RepoConnection,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CountNode {
    total_count: u64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ContributionsCollection {
    contribution_calendar: ContributionCalendar,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ContributionCalendar {
    total_contributions: u64,
    weeks: Vec<CalendarWeek>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CalendarWeek {
    contribution_days: Vec<CalendarDay>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CalendarDay {
    date: String,
    contribution_count: u32,
    contribution_level: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RepoConnection {
    nodes: Option<Vec<Option<RepoNode>>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RepoNode {
    name_with_owner: String,
    is_private: bool,
    default_branch_ref: Option<BranchRef>,
}

#[derive(Deserialize)]
struct BranchRef {
    target: Option<GitTarget>,
}

#[derive(Deserialize)]
struct GitTarget {
    history: Option<CommitHistory>,
}

#[derive(Deserialize)]
struct CommitHistory {
    nodes: Option<Vec<Option<CommitNode>>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CommitNode {
    oid: String,
    committed_date: String,
    message_headline: String,
}

