use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Debug, Parser)]
#[command(
    name = "shella-rs",
    version,
    about = "Shell interactif avec bootstrap de projets",
    disable_help_subcommand = true
)]
pub struct Cli {
    /// Dossier de configuration (équivalent de SHELLA_CONFIG_DIR)
    #[arg(long, env = "SHELLA_CONFIG_DIR", global = true)]
    pub config_dir: Option<PathBuf>,

    /// Relancer l'assistant de première configuration
    #[arg(long)]
    pub setup: bool,

    /// Restaurer les templates embarqués
    #[arg(long)]
    pub refresh_templates: bool,

    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Debug, Subcommand)]
pub enum Commands {
    /// Créer ou lister des projets
    Project {
        #[command(subcommand)]
        action: ProjectAction,
    },
    /// Lister les templates disponibles
    Templates,
    /// Afficher un message
    Echo { words: Vec<String> },
    /// Afficher le dossier courant
    Pwd,
    /// Changer de dossier
    Cd { path: Option<String> },
    /// Vérifier si un nom est un builtin ou un exécutable
    Type { name: String },
    /// Afficher l'aide détaillée
    Help,
    /// Ouvre l'interface plein écran
    Ui,
}

#[derive(Debug, Subcommand)]
pub enum ProjectAction {
    /// Créer un projet
    Create {
        /// Nom du projet (demandé si absent)
        name: Option<String>,
        /// Template à utiliser
        #[arg(long)]
        template: Option<String>,
        /// Dossier de destination (défaut : `projects_dir` de la config)
        #[arg(long, value_name = "DOSSIER")]
        dir: Option<PathBuf>,
        /// Initialiser un dépôt git
        #[arg(long, conflicts_with = "no_git")]
        git: bool,
        /// Ne pas initialiser git
        #[arg(long)]
        no_git: bool,
    },
    /// Lister les projets
    List,
}

impl Cli {
    /// Utilisé dans le shell pour distinguer un builtin d'une commande externe.
    pub fn builtin_names() -> &'static [&'static str] {
        &[
            "project",
            "templates",
            "echo",
            "pwd",
            "cd",
            "type",
            "help",
            "exit",
            "ui",
        ]
    }
}
