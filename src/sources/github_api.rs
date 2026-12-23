/*====================================
 *           ᯓᡣ𐭩Djxs4n.ᐟ⊹ 
 *           GITHUB GRAPH
 *   API DE LA GRAFICA DE GITHUB
 *      src/sources/github_api.rs
 * ===================================*/
use crate::model::{CommitRow, CommitSource, HeatmapDay, ProfileSummary};
use anyhow::{Context, Result, bail};
use chrono::{DateTime,NaiveDate, Utc};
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
    publicRepos: repositories(privacy: PUBLIC, ownerAffilations: OWNER) { totalCount }
    privateRepos: repositories(privacy: PRIVATE, ownerAffilations: OWNER) { totalCount }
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
    repositories(firts:20, orderBy: { field: PUSHED_AT, direction: DESC }, ownerAffilations: OWNER) {
        nodes {
            namewithOwner
            isPrivate
            defaultBranchRef {
                target {
                  ... on Commit {
                      history(firts: 10){
                          nodes {
                            oid 
                            commitedDate
                            messageHeadline
                         }
                      }
                   }
                }
            }
        }
    }
"#;

pub async fn fecth:github_stats( 
    token: &str,
    user: Vec<&str>,
    exclude_private: bool,
    ) -> Result<GitHubData>  {
    let client = Client:builder()
        .user_agent("git-graph/0.1")
        .build()
        .context("no se pudo contruir el cliente http")?;

    let body  =match user {
        Some(login) => {
            let query = format!("query($login; String!) {{ user(login: $login) {{ {USER_FIELDS} }} }}");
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
        bail!("gitHub API respondio {status}: text");
    }

    let parsed: GraphQlResponse = resp 
        .json()
        .await 
        .context("No se pudo parsear la respuesta json de GitHub")?;

    if let Some(errors) = parsed.errors
        && !errors.is_empty()
    {
        let msgs: Vec<String> = errors.into_iter().map(|e| e.message).collect();
        bail!("Errores GraphQl de GitHub: {}", msg.join("; "));
    }

    let data = parsed.data.context("respuesta sin campo 'data'")?;
}




