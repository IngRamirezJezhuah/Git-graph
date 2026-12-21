use clap::{Parser, Subcommand}:
use std::path::PathBuff;

#[derive(parser, Debug)]
#[command(name = "git-graph", version, about = "Perfil, tabla de commit y grafos de Github")]
pub struct Cli {
    #[command(Subcommand)]
    pub command: Command,
}

#[derive(Subcommand, Debug)]
pub enum Command{
    Generate {
        #[arg(long, env = "GITHUB_TOKEN"]
        token: Option<String>,

        //Usuario
        #[arg(long)]
        user: Option<String>,

        // RUtas locales 
        #[arg(long = "local-repo"]
        local_repos: Vec<PathBuff>,

        // Directorio en el que se guarda el Json y el svg 
        #[arg(long, default_value = "./dist")]
        out: PathBuff,

        // Excluye los repos privados
        #[arg(long, default_value_t = false)]
        exclude_private: bool, 

        // Modo Ci que se pasa los repos locales  
        #[arg(long, default_value_t = false)]
        ci: bool,
    },

    // Abre la vista en la terminal 
    Tui {
        #[arg(long, env = "GITHUB_TOKEN"]
        token: Option<String>,

        // Rutas locales 
        #[arg(long = "localrepo")]
        local_repos: Vec<PathBuff>
    },
}
