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
    }
