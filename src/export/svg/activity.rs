/*====================================
 *           ᯓᡣ𐭩Djxs4n.ᐟ⊹ 
 *           GITHUB GRAPH
 *     SVG DE LAS ACTIVIDADES DE REPOS 
 *      src/sources/github_api.rs
 * ===================================*/

use super::{SHARED_STYLE, escape_xml};
use crate::model::StatsPayload;
use std::fmt::Write;

pub fn render(payload: &StatsPayload) -> String {
    let width = 760usize;
    let height = 280usize;

    let months: Vec<_> = payload
        .activity 
        .by_month 
        .iter()
        .rev()
        .take(12)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();

    let max_count = months.iter().map(|m| m.count).max().unwrap_or(1).max(1);

    let mut body = String::new();
    let _ = writeln!(
        body, 
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}">"#
        );
    let _ = writeln!(body, "<style>{SHARED_STYLE}</style>");
    let _ = writeln!(
        body,
        r#"<rect class="bg" x="0.5" y="0.5" width="{}" height="{}" rx="8"/>"#,
        width - 1,
        height - 1
    );

    let _ = writeln!(
        body,
        r#"<text class="title" x="20" y="28">Actividad mensual — @{}</text>"#,
        escape_xml(&payload.profile.login)
    );

    let cards = [
        ("Contribuciones", payload.profile.total_commits),
        ("Repos públicos", payload.profile.public_repos),
        ("Repos privados", payload.profile.private_repos),
        ("Seguidores", payload.profile.followers),
    ];

    for (i, (label, val)) in cards.iter().enumerate() {
        let cx = 20 + i * 182;
        let _ = writeln!(
            body,
            r#"<rect x="{cx}" y="44" width="170" height="48" rx="6" fill="var(--card)" stroke="var(--border)"/>"#
        );
        let _ = writeln!(
            body,
            r#"<text class="muted" x="{}" y="62">{label}</text>"#,
            cx + 12
        );
        let _ = writeln!(
            body,
            r#"<text x="{}" y="82" font-size="16" font-weight="700">{val}</text>"#,
            cx + 12
        );
    }

    let chart_x = 30usize;
    let chart_bottom = 240usize;
    let chart_h = 115usize;
    let slot_w = if months.is_empty() { 50 } else { 700 / months.len() };
    let bar_w = slot_w.saturating_sub(14).max(12);

    let _ = writeln!(
        body,
        r#"<line x1="{chart_x}" y1="{chart_bottom}" x2="{}" y2="{chart_bottom}" stroke="var(--border)"/>"#,
        width - 30
    );

    for (i, m) in months.iter().enumerate() {
        let bx = chart_x + i * slot_w + (slot_w - bar_w) / 2;
        let bh = ((m.count as f64 / max_count as f64) * chart_h as f64).round() as usize;
        let by = chart_bottom - bh;
        let short_label = m.label.get(2..).unwrap_or(&m.label);

        let _ = writeln!(
            body,
            r#"<rect x="{bx}" y="{by}" width="{bar_w}" height="{bh}" rx="3" fill="var(--accent)"><title>{}: {}</title></rect>"#,
            escape_xml(&m.label),
            m.count
        );
        let _ = writeln!(
            body,
            r#"<text class="muted" x="{}" y="{}" text-anchor="middle">{}</text>"#,
            bx + bar_w / 2,
            by.saturating_sub(5),
            m.count
        );
        let _ = writeln!(
            body,
            r#"<text class="muted" x="{}" y="{}" text-anchor="middle">{}</text>"#,
            bx + bar_w / 2,
            chart_bottom + 16,
            escape_xml(short_label)
        );
    }

    body.push_str("</svg>\n");
    body
}
