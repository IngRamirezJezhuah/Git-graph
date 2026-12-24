/*====================================
 *           ᯓᡣ𐭩Djxs4n.ᐟ⊹ 
 *           GITHUB GRAPH
 *   API DEL MERGE PAR ALA GRAFICA
 *      src/sources/github_api.rs
 * ===================================*/

use crate::model::{
    ActivitySeries, CommitRow, CommitSource, HeatmapDay, LabeledCount, ProfileSummary, StatsPayload,
};

use chrono::{ Datelike,Timelike, Utc };

use std::collections::{ BTreeMap, HashMap };

pub fn build_payload(
    profile: ProfileSummary,
    heatmap: Vec<HeatmapDay>,
    api_commits: Vec<CommitRow>,
    local_commits: Vec<CommitRow>,
) -> StatsPayload {
    let mut by_sha: HashMap<String, CommitRow> = HashMap::new();

    for commit in api_commits {
        by_sha.insert(commit.sha.clone(), commit);
    }

    for mut local in local_commits {
        if let Some(existing) = by_sha.get_mut(&local.sha) {
            existing.source = CommitSource::Merged;
        } else {
            local.source = CommitSource::Local;
            by_sha.insert(local.sha.clone(), local);
        }
    }

    let mut commits: Vec<CommitRow> = by_sha.into_values().collect();
    commits.sort_by(|a, b| b.date.cmp(&a.date));

    let activity = compute_activity(&heatmap, &commits);

    StatsPayload {
        schema_version: "1.0".to_string(),
        generated_at: Utc::now(),
        profile,
        heatmap,
        activity,
        commits,
    }
}

fn compute_activity(heatmap: &[HeatmapDay], commits: &[CommitRow]) -> ActivitySeries {
    let mut months: BTreeMap<String, u64> = BTreeMap::new();
    let mut weekdays = [0u64; 7];

    for day in heatmap {
        let key = format!("{:04}-{:02}", day.date.year(), day.date.month());
        *months.entry(key).or_insert(0) += u64::from(day.count);

        let idx = day.date.weekday().num_days_from_monday() as usize;
        weekdays[idx] += u64::from(day.count);
    }

    let mut hours = [0u64; 24];
    for c in commits {
        hours[c.date.hour() as usize] += 1;
    }

    let weekdays_names = ["Lun", "Mar", "Mier", "Juev", "Vier", "Sab", "Dom"];

    ActivitySeries {
        by_month: months
            .into_iter()
            .map(|(label, count)| LabeledCount { label, count })
            .collect(),
        by_weekday: weekdays_names
            .iter()
            .enumerate()
            .map(|(i, name)| LabeledCount {
                label: (*name).to_string(),
                count: weekdays[i],
            })
            .collect(),
        by_hour: (0..24)
            .map(|h| LabeledCount {
                label: format!("{h:02}:00"),
                count: hours[h],
            })
            .collect(),
    }
}
