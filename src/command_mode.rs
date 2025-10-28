use log::log;
use crate::{cli::Commands, logic};
use crate::errors::TodoError;

pub fn handle_command(cmd: Commands) -> bool {
    execute_command(cmd).unwrap_or_else(|e| {
        match e {
            TodoError::NotFound(id) => eprintln!("❌ Tâche {} introuvable.", id),
            TodoError::Io(err) => eprintln!("💾 Erreur fichier: {}", err),
            TodoError::Json(err) => eprintln!("⚠️  Erreur JSON: {}", err),
            TodoError::InvalidInput(err) => eprintln!("⚠️  Erreur d'entrée: {}", err)
        }
        true // on continue le programme malgré l'erreur
    })
}

fn execute_command(cmd: Commands) -> Result<bool, TodoError> {
    match cmd {
        Commands::Add { text, due } => {
            let title = text.join(" "); // recompose la phrase
            logic::add_task(title, due)?;
        },
        Commands::List => logic::list_tasks()?,
        Commands::Start { id } => logic::start_task(id)?,
        Commands::Done { id } => logic::done_task(id)?,
        Commands::Quit => return Ok(false),
        Commands::Clean => logic::clean_tasks()?,
        Commands::Overdue => logic::list_overdue()?,
        Commands::Export { format } => {
            logic::export_tasks(&format)?;
        }
    }
    Ok(true)
}
