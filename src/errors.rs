use std::io;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum TodoError {
    #[error("Erreur d'E/S: {0}")]
    Io(#[from] io::Error),

    #[error("Erreur de sérialisation JSON: {0}")]
    Json(#[from] serde_json::Error),

    #[error("Tâche avec l'ID {0} introuvable")]
    NotFound(usize),

    #[error("Entrée invalide")]
    InvalidInput(String),
    
    
}
