/*====================================
 *           ᯓᡣ𐭩Djxs4n.ᐟ⊹ 
 *           GITHUB GRAPH
 *          SVG DE LA TABLA 
 *            DE COMMITS 
 *      src/sources/github_api.rs
 * ===================================*/

use super::{SHARED_STYLE, escape_xml, truncate_chars};
use crate::model::{CommitSource, StatsPayload};
use std::fmt::Write;

pub fn render(payload: &StatsPayload) -> String {
    let rows: Vec<_> = payload.commits.iter().take(10).collect();
    let width = 760usize;
    let row_h = 28usize;
    let header_y = 58usize;
    let height = header_y + 24 + rows.len().max(1) * row_h + 18;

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
        r#"<text class="title" x="20" y="28">Últimos commits — @{}</text>"#,
        escape_xml(&payload.profile.login)
    );

    let _ = writeln!(body, r#"<text class="muted" x="20" y="{header_y}">FECHA</text>"#);
    let _ = writeln!(body, r#"<text class="muted" x="115" y="{header_y}">REPOSITORIO</text>"#);
    let _ = writeln!(body, r#"<text class="muted" x="315" y="{header_y}">MENSAJE</text>"#);
    let _ = writeln!(body, r#"<text class="muted" x="685" y="{header_y}">ORIGEN</text>"#);
    let _ = writeln!(
        body,
        r#"<line x1="20" y1="{}" x2="{}" y2="{}" stroke="var(--border)"/>"#,
        header_y + 8,
        width - 20,
        header_y + 8
    );

    if rows.is_empty() {
        let _ = writeln!(
            body,
            r#"<text class="muted" x="20" y="{}">No hay commits para mostrar.</text>"#,
            header_y + 32
        );
    } else {
        for (i, c) in rows.iter().enumerate() {
            let y = header_y + 30 + i * row_h;
            let date_str = c.date.format("%Y-%m-%d").to_string();
            let repo_str = escape_xml(&truncate_chars(&c.repo, 24));
            let msg_str = escape_xml(&truncate_chars(&c.message, 48));
            let src_str = match c.source {
                CommitSource::Api => "api",
                CommitSource::Local => "local",
                CommitSource::Merged => "merged",
            };

            let _ = writeln!(body, r#"<text class="muted" x="20" y="{y}">{date_str}</text>"#);
            let _ = writeln!(body, r#"<text x="115" y="{y}" font-size="12">{repo_str}</text>"#);
            let _ = writeln!(body, r#"<text x="315" y="{y}" font-size="12">{msg_str}</text>"#);
            let _ = writeln!(body, r#"<text class="muted" x="685" y="{y}">{src_str}</text>"#);
        }
    }

    body.push_str("</svg>\n");
    body
}
