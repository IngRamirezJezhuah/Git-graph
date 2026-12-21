# Arquitectura del Proyecto

```plaintext
Git-Graph/
├── Cargo.toml
├── Cargo.lock
├── README.md
├── action.yml                  # Para reutilizar Git-Graph como GitHub Action
├── .github/
│   └── workflows/
│       └── stats.yml           # Workflow template para forks/usuarios
└── src/
    ├── main.rs                 # Entrada CLI (clap) y despacho de subcomandos
    ├── config.rs               # Token, usuario, repos locales, exclusiones
    ├── model.rs                # Esquema unificado (Profile, Heatmap, Activity, CommitRow)
    ├── sources/
    │   ├── mod.rs
    │   ├── github_api.rs       # GraphQL (contributionsCollection) + REST fallback
    │   └── local_git.rs        # Escaneo de repos locales vía `git log`
    ├── merge.rs                # Fusión y deduplicación por SHA (API + local)
    ├── export/
    │   ├── mod.rs
    │   ├── json.rs             # Serialización estable (schema_version: "1.0")
    │   └── svg/
    │       ├── mod.rs          # Paletas light/dark (@media prefers-color-scheme)
    │       ├── heatmap.rs      # Calendario 52x7 semanas estilo GitHub
    │       ├── activity.rs     # Gráfico temporal (commits por mes/semana/hora)
    │       └── table.rs        # Tabla resumen de commits por repo/lenguaje
    └── tui/
        ├── mod.rs              # Loop de eventos (ratatui + crossterm)
        ├── state.rs            # Estado de pestañas, filtros y scroll
        └── ui.rs               # Render de Perfil, Tabla de commits y Grafo ASCII/Braille
```

