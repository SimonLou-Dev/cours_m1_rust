use std::{env, fs};
use std::fs::OpenOptions;
use std::io::{Read, Write};
use std::path::Path;
use colored::Colorize;
use crate::errors::TodoError;
use crate::todo::Task;


fn file_path() -> String {
    env::var("TODO_FILE").unwrap_or_else(|_| "todo.json".to_string())
}

type Result<T> = std::result::Result<T, TodoError>;
pub fn init_file() -> Result<()> {
    if !Path::new(&file_path()).exists() {
        fs::write(file_path(), "[]")?;
        println!("{}", format!("📁 Fichier {} créé.", file_path()).dimmed().italic());
    }
    Ok(())
}


// Charger toutes les tâches depuis le fichier JSON
pub fn load_tasks() -> Result<Vec<Task>> {
    let mut file = OpenOptions::new().read(true).open(file_path())?;

    let mut contents = String::new();
    file.read_to_string(&mut contents)?;

    if contents.trim().is_empty() {
        return Ok(Vec::new());
    }

    let tasks = serde_json::from_str::<Vec<Task>>(&contents)?;
    Ok(tasks)
}

// Sauvegarder toutes les tâches dans le fichier JSON
pub fn save_tasks(tasks: &Vec<Task>) -> Result<()> {
    let json = serde_json::to_string_pretty(tasks)?; // ✅ propage automatiquement les erreurs JSON

    let mut file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(file_path())?; // ✅ propage l’erreur d’ouverture du fichier

    file.write_all(json.as_bytes())?; // ✅ propage l’erreur d’écriture
    Ok(())
}