use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize };

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatsPayload {
    pub schema_version: String,
    pub generated_at: DateTime<Utc>,
    pub profile: ProfileSummary,
    pub heatmap: Vec<HeatmapDay>,
    pub activity: ActivitySeries,
    pub commits: Vec<CommitRow>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfileSummary {
    pub login: String,
    pub name: Option<String>,
    pub total_commits: u64,
    pub public_repos: u64,
    pub private_repos: u64,
    pub followers: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HeatmapDay {
    pub date: NaiveDate,
    pub count: u32,
    // nivel de intensidad 0..4 y que es la escala de git 
    pub level: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ActivitySeries {
    pub by_month: Vec<LabeledCount>,
    pub by_weekday: Vec<LabeledCount>,
    pub by_hour: Vec<LabeledCount>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LabeledCount {
    pub label: String,
    pub count: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommitRow {
    pub sha: String,
    pub repo: String,
    pub date: DateTime<Utc>,
    pub message: String,
    pub source: CommitSource,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum CommitSource {
    Api,
    Local,
    Merged,
}







