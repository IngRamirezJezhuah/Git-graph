# Plan de Hitos (Orden de desarrollo)

- Hito 1 (Arranque — ahora): 
    Esqueleto compilable en Rust (Cargo.toml, .gitignore, src/main.rs, src/config.rs, src/model.rs).

- Hito 2 (Fuentes de datos + JSON): 
    Crear src/sources/mod.rs, src/sources/github_api.rs, src/sources/local_git.rs, src/merge.rs y src/export/json.rs.

- Hito 3 (Generadores SVG): 
    Crear src/export/mod.rs, src/export/svg/mod.rs, heatmap.rs, activity.rs y table.rs.

- Hito 4 (TUI + GitHub Actions): 
    Crear src/tui/mod.rs, state.rs, ui.rs, completar action.yml y .github/workflows/stats.yml. Resultado: interfaz interactiva en terminal y pipeline listo para forks con publicación en rama generated.

- [] 1 
- [] 2 
- [] 3 
- [] 4 
