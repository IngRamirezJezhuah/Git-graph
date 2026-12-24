/*====================================
 *           ᯓᡣ𐭩Djxs4n.ᐟ⊹ 
 *           GITHUB GRAPH
 *     EL EXPORTADOR DE JSON
 *      src/sources/github_api.rs
 * ===================================*/

use crate::model::StatsPayload;
use anyhow::{Context, Result};
use std::fs;
use std::path::Path;

pub fn write_stats_json(payload: &StatsPayload, out_dir: &Path) -> Result<()> {
    fs::create_dir_all(out_dir)
        .with_context(|| format!("No se pudo crear el directorio {:?}", out_dir))?;

    let target = out_dir.join("stats.json");
    let json = serde_json::to_string_pretty(payload)
        .context("Error serializando StatsPayload a JSON")?;

    fs::write(&target, json)
        .with_context(|| format!("No se pudo escribir {:?}", target))?;

    Ok(())
}
