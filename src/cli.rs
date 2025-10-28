use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(name = "todo_rust")]
#[command(about = "CLI de TODO en Rust")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Ajouter une nouvelle tâche
    Add {
        /// Le texte décrivant la tâche à ajouter
        #[arg(required = true, num_args(1..))]
        text: Vec<String>,

        /// Date d’échéance au format DD/MM/YYYY (facultatif)
        #[arg(long)]
        due: Option<String>,
    },

    /// Lister toutes les tâches
    List,

    /// Démarrer une tâche
    Start {
        /// L'identifiant unique de la tâche à démarrer
        #[arg(help = "ID de la tâche à démarrer")]
        id: usize,
    },

    /// Marquer une tâche comme terminée
    Done {
        /// L'identifiant unique de la tâche à terminer
        #[arg(help = "ID de la tâche à marquer comme terminée")]
        id: usize,
    },

    /// Supprimer les tâches terminées et réindexer les autres
    Clean,

    /// Liste les tâches en retard
    Overdue,

    /// Exporter les tâches (markdown ou csv)
    Export {
        #[arg(long, value_parser = ["markdown", "csv"])]
        format: String,
    },

    /// Quitter le programme
    Quit,
}
