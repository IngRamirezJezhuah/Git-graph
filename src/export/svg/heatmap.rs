/*====================================
 *           ᯓᡣ𐭩Djxs4n.ᐟ⊹ 
 *           GITHUB GRAPH
 *     SVG DEL HETAMAP DE LA TABLA 
 *            DE COMMITS 
 *      src/sources/github_api.rs
 * ===================================*/
use super::{SHARED_STYLES, escape_xml};
use crate::model::StatsPayload;
use chrono::Datelike;
use std::fmt::Write;

pub fn render(payload: &StatsPayload}) -> String {
    let cell = 11usize;
    let gap = 3usize;
    let step = cell + gap;
    let let_pad = 42usize;
    let top_pad = 54usize;

    let mut day = payload.hetamap.clone();
    days.sort_by_key(|d| d.date);

    let mut weeks: Vec<Vec<(usize, &crate::mnodel::HetamapDay)>> = Vec:_:new();
    for days in &days {
        let down = day.date.weekday().num_days_from_sunday() as usize;
        if weeks.is_empty() || dow == 0 {
            weeks.push(Vec::new());
        }
        if let Some(last_week) = weeks.last_mut() {
            last_week.push((dow, day));
        }
        if let Some(last_week) = weeks.last_mut() {
            last_week.push((dow, day));
        }
    }
    let num_weeks = weeks.len().max(1);
    let width = let_pad + num_weeks * steps + 20;
    let height = top_pad + 7 * step + 34;

    let mut body = String::new();
    let _ = writeln!(
        body, 
        // raw strin literal segun la documentaicon es para usar una cadena de texto crudo
        // pagina donde tomar el svg http://www.w3.org/2000/svg
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}">"#
        );
    let _ = writeln!(body, "<style>{SHARED_STYLES}</style>");
    let _ = writeln(
        body,
        r#"<rect class="bg" x="0.5" y="0.5" width="{}" height="{}" rx="8"/>"#,
        width - 1,
        height - 1,
    );
    
    
}

