/*====================================
 *           ᯓᡣ𐭩Djxs4n.ᐟ⊹ 
 *           GITHUB GRAPH
 *     SVG DEL HETAMAP DE LA TABLA 
 *            DE COMMITS 
 *      src/sources/github_api.rs
 * ===================================*/
use super::{SHARED_STYLE, escape_xml};
use crate::model::StatsPayload;
use chrono::Datelike;
use std::fmt::Write;

pub fn render(payload: &StatsPayload) -> String {
    let cell = 11usize;
    let gap = 3usize;
    let step = cell + gap;
    let left_pad = 42usize;
    let top_pad = 54usize;

    let mut days = payload.heatmap.clone();
    days.sort_by_key(|d| d.date);

    let mut weeks: Vec<Vec<(usize, &crate::model::HeatmapDay)>> = Vec::new();
    for day in &days {
         let dow = day.date.weekday().num_days_from_sunday() as usize;
         if weeks.is_empty() || dow == 0 {
             weeks.push(Vec::new());
         }
         if let Some(last_week) = weeks.last_mut() {
             last_week.push((dow, day));
         }
     }
     let num_weeks = weeks.len().max(1);
     let width = left_pad + num_weeks * step + 20;
    let height = top_pad + 7 * step + 34;

    let mut body = String::new();
    let _ = writeln!(
        body, 
        // raw strin literal segun la documentaicon es para usar una cadena de texto crudo
        // pagina donde tomar el svg http://www.w3.org/2000/svg
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}">"#
        );
        let _ = writeln!(body, "<style>{SHARED_STYLE}</style>");
     let _ = writeln!(
         body,
         r#"<rect class="bg" x="0.5" y="0.5" width="{}" height="{}" rx="8"/>"#,
         width - 1,
         height - 1
    );
     let title = format!(
         "@{} — {} contribuciones en el último año",
         escape_xml(&payload.profile.login),
         payload.profile.total_commits
     );
     let _ = writeln!(body, r#"<text class="title" x="18" y="26">{title}</text>"#);
 
     let day_labels = [(1, "Lun"), (3, "Mier"), (5, "Vier")];
     for (row, label) in day_labels {
         let y = top_pad + row * step + 9;
         let _ = writeln!(body, r#"<text class="muted" x="14" y="{y}">{label}</text>"#);
     }
 
     let month_names = ["", "Ene", "Feb", "Marz", "Abr", "May", "Jun", "Jul", "Ago", "Sep", "Oct", "Nov", "Dic"];
     let mut last_month = 0u32;
 
     for (col, week) in weeks.iter().enumerate() {
         let x = left_pad + col * step;
         if let Some((_, first_day)) = week.first() {
           let m = first_day.date.month();
           if m != last_month {
               last_month = m;
               let m_label = month_names.get(m as usize).copied().unwrap_or("");
               let _ = writeln! (
                   body,
                   r#"<text class="muted" x="{x}" y="{}">{m_label}</text>"#,
                   top_pad - 8
               );
           }
       }

       for (row, day) in week {
           let y = top_pad + row * step;
           let color_var = match day.level {
               1 => "var(--l1)",
               2 => "var(--l2)",
               3 => "var(--l3)",
               4 => "var(--l4)",
               _ => "var(--l0)",
           };
           let _ = writeln!(
               body,
               r#"<rect x="{x}" y="{y}" width="{cell}" height="{cell}" rx="2" fill="{color_var}"><title>{}: {} commits</title></rect>"#,
                day.date, day.count
           );

       }
   }

   let legend_y = height - 20; 
   let legend_x = width.saturating_sub(145);
   let _ = writeln!(
       body,
       r#"<text class="muted" x="{legend_x}" y="{}">Less</text>"#,
       legend_y + 9
   );
   for lvl in 0..=4usize {
       let lx = legend_x + 30 + lvl * (cell + 3);
       let _ = writeln!(
           body,
           r#"<rect x="{lx}" y="{legend_y}" width="{cell}" height="{cell}" rx="2" fill="var(--l{lvl})"/>"#
       );
   }
   let _ = writeln!(
       body,
       r#"<text class="muted" x="{}" y="{}">More</text>"#,
       legend_x + 30 + 5 * (cell + 3) + 4,
       legend_y + 9
   );

   body.push_str("</svg>\n");
   body
}
