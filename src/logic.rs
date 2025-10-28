use chrono::NaiveDate;
use crate::errors::TodoError;
use crate::todo::{Task, Status};
use crate::saver::{load_tasks, save_tasks};

type Result<T> = std::result::Result<T, TodoError>;

pub fn add_task(text: String, due: Option<String>) -> Result<()> {
    let mut tasks = load_tasks()?; // ✅ propage erreur JSON/IO
    let id = tasks.len() + 1; //  éviter id=0 si vide

    let due_date = if let Some(d) = due {
        match NaiveDate::parse_from_str(&d, "%Y-%m-%d") {
            Ok(date) => Some(date),
            Err(_) => {
                println!("⚠️  Format de date invalide. Utilise YYYY-MM-DD.");
                None
            }
        }
    } else {
        None
    };

    let task = Task {
        id,
        title: text.clone(),
        status: Status::Todo,
        due_date
    };

    tasks.push(task);
    save_tasks(&tasks)?;

    println!("➕ Tâche ajoutée: {}", text);
    Ok(())
}

pub fn list_overdue() -> Result<()> {
    let today = chrono::Local::now().date_naive();
    let tasks = load_tasks()?;
    let overdue: Vec<_> = tasks
        .into_iter()
        .filter(|t| t.status != Status::Done)
        .filter(|t| t.due_date.map(|d| d < today).unwrap_or(false))
        .collect();

    if overdue.is_empty() {
        println!("🎉 Aucune tâche en retard !");
    } else {
        println!("⚠️  Tâches en retard :");
        for t in overdue {
            println!("- [{}] {} (échéance: {})", t.id, t.title, t.due_date.unwrap());
        }
    }
    Ok(())
}

pub fn list_tasks() -> Result<()> {
    let tasks = load_tasks()?;
    if tasks.is_empty() {
        println!("Aucune tâche !");
    } else {
        for task in tasks {
            let status_icon = match task.status {
                Status::Todo => "📝",
                Status::Started => "🚀",
                Status::Done => "✅",
            };
            let due_info = match task.due_date {
                Some(date) => format!(" - échéance: {}", date),
                None => "".to_string(),
            };
            println!("{} [{}] {}{}", task.id, status_icon, task.title, due_info);
        }
    }
    Ok(())
}

pub fn start_task(id: usize) -> Result<()> {
    let mut tasks = load_tasks()?;
    if let Some(task) = tasks.iter_mut().find(|t| t.id == id) {
        task.status = Status::Started;
        println!("🚀 Tâche {} démarrée: {}", id, task.title);
        save_tasks(&tasks)?;
        Ok(())
    } else {
        Err(TodoError::NotFound(id))
    }
}

pub fn clean_tasks() -> Result<()> {
    let tasks = load_tasks()?;
    let number_of_tasks: usize = tasks.len();

    // On garde uniquement les tâches non terminées
    let mut active_tasks: Vec<Task> = tasks
        .into_iter()
        .filter(|t| t.status != Status::Done)
        .collect();

    if active_tasks.len() == number_of_tasks {
        println!("🧹 Aucune tâche à nettoyer !");
        return Ok(());
    }
    for (new_id, task) in active_tasks.iter_mut().enumerate() {
        task.id = new_id + 1;
    }

    // Sauvegarde
    save_tasks(&active_tasks)?;

    println!("🧼 Nettoyage terminé. Tâches restantes : {}", active_tasks.len());
    Ok(())
}

pub fn done_task(id: usize) -> Result<()> {
    let mut tasks = load_tasks()?; // ✅
    if let Some(task) = tasks.iter_mut().find(|t| t.id == id) {
        task.status = Status::Done;
        println!("✅ Tâche {} terminée: {}", id, task.title);
        save_tasks(&tasks)?; // ✅
        Ok(())
    } else {
        Err(TodoError::NotFound(id)) // ✅ pas de ; ici sinon tu perds l’erreur
    }
}
