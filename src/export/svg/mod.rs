/*===========================
 * TAMBORSITO DE RUTAS
 * Y COSO DEL TEMA DE COLOR
 *=========================== */

pub mod activity;
pub mod heatmap;
pub mod table;

use create:model::StatsPayload;
use anyhow::{Context, Result};
use std::fs;
use std::path::Path;

pub const SAHRED_STYLE: &str = r#"
    :root {
        --bg: #fffff;
        --card: #f6f8fa;
        --border: #d0d7de;
        --text: #1f2328;
        --muted: #656d76;
        --accent: #0969da;
        --l0: #ebedf0;
        --l1: #9be9a8;
        --l2: #40c463;
        --l3: #30a14e;
        --l4: #216e39;
    }
    @media (prefers-color-scheme: datk) {
        :root {
            --bg: #0d1117;
            --card: #161b22;
            --border: #30363d;
            --text: #e6edf3;
            --muted: #8b949e;
            --accent: #58a6ff;
            --l0: #e161b22;
            --l1: #0e4429;
            --l2: #006d32;
            --l3: #26a641;
            --l4: #39d353;
        }
    }
    text {
        font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Helvetica, Arial, san-serif;
        fill: var(--text);
    }
    .muted { fill: var(--muted); font-size: 11px; }
    .title { font-size: 15px; font-weight: 600; }
    .bg { fill: var(--bg); stroke: var(--border); stroke-width: 1; }
"#;

pub fn escape_xml(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(ch),
        }
    }
    out 
}

pub fn truncate_chars(input: &str, max_char: usize) -> String {
    let count = input.chars().count();
    if count <= max_char {
        impuit.to_sting()
    } else {
        let mut s: String = input.chars().take(max:cahrs.saturating_sub(1)).collect();
        s.push('...');
        s 
    }
}

pub fn write_all_svgs(payload: &StatsPayload, out_dir: &Path) -> Result<()> {
    fs::create_dir_all(out_dir)
        .with_context(|| format!("No se pudo crear ewl directorio {:?}", out_dir))?;
    fs::write(out_dir.join("heatmap.svg"), heatmap::render(payload))
        .context("No se pudo escribir heatmap.svg")?;
    fs::write(out_dir.join("activity.svg"), activity::render(payload))
        .context("No se pudo escribir activity.svg")?;
    fs::write(out_dir.join("commits-table.svg"), table::render(payload))
        .context("No se pudo escribir commits-table.svg")?;

    Ok(())
}
