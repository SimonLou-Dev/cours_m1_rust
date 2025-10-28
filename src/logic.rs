use chrono::{Local, NaiveDate, Datelike};
use colored::Colorize;
use serde::__private228::de::IdentifierDeserializer;
use crate::errors::TodoError;
use crate::todo::{Task, Status};
use crate::saver::{load_tasks, save_tasks};
use std::fs::File;
use std::io::Write;

type Result<T> = std::result::Result<T, TodoError>;

pub fn add_task(text: String, due: Option<String>) -> Result<()> {
    let mut tasks = load_tasks()?; // ✅ propage erreur JSON/IO
    let id = tasks.len() + 1; //  éviter id=0 si vide

    let due_date = if let Some(d) = due {
        match NaiveDate::parse_from_str(&d, "%d/%m/%Y") {
            Ok(date) => Some(date),
            Err(_) => {
                println!("{}", "⚠️  Format de date invalide. Utilise DD/MM/YYYY.".bold().red());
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

    println!("{}", format!("➕ Tâche ajoutée: {}", text).green());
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
        println!("{}", "🎉 Aucune tâche en retard !".green());
    } else {
        println!("{}", "⚠️  Tâches en retard :".red().bold());
        for t in overdue {
            println!("{}", format!("- [{}] {} (échéance: {})", t.id, t.title, t.due_date.unwrap()).red());
        }
    }
    Ok(())
}

pub fn list_tasks() -> Result<()> {
    let mut tasks = load_tasks()?;
    if tasks.is_empty() {
        println!("{}", "📭 Aucune tâche !".dimmed().italic());
        return Ok(());
    }

    // Tri : TODO → STARTED → DONE
    tasks.sort_by_key(|t| match t.status {
        Status::Todo => 0,
        Status::Started => 1,
        Status::Done => 2,
    });

    println!("\n{}", "📋 Liste des tâches (triées par statut) :".bold().underline());

    //a Grouper par statut
    let today = Local::now().date_naive();

    let groups = [
        (Status::Todo, "📝 À faire".white().bold()),
        (Status::Started, "🚀 En cours".blue().bold()),
        (Status::Done, "✅ Terminées".green().bold()),
    ];

    for (status, title) in groups {
        let section: Vec<&Task> = tasks.iter().filter(|t| t.status == status).collect();
        if section.is_empty() {
            continue;
        }

        println!("\n{}", title);
        println!("{}", "─".repeat(45).dimmed());

        for t in section {
            let due_str = if let Some(due) = t.due_date {
                // Calcul du nombre de jours restants
                let diff_days = (due - today).num_days();

                // Format européen : jj/mm/aaaa
                let formatted_date = format!("{:02}/{:02}/{}", due.day(), due.month(), due.year());

                if t.status == Status::Done {
                    // ✅ Tâche terminée → date grisée
                    format!("{}", format!("échéance: {}", formatted_date).dimmed().italic())
                } else if diff_days < 0 {
                    // ⚠️ Dépassée
                    format!(
                        "{}",
                        format!("échéance: {} (en retard de {} j) ⚠️", formatted_date, diff_days.abs())
                            .red()
                            .bold()
                    )
                } else if diff_days == 0 {
                    // 📅 Aujourd’hui
                    format!("{}", format!("échéance: {} (aujourd’hui)", formatted_date).yellow().bold())
                } else {
                    // 🕐 À venir
                    format!(
                        "{}",
                        format!("échéance: {} (dans {} j)", formatted_date, diff_days)
                            .cyan()
                            .bold()
                    )
                }
            } else {
                "".to_string()
            };

            let status_color = match t.status {
                Status::Todo => |s: &str| s.white(),
                Status::Started => |s: &str| s.blue(),
                Status::Done => |s: &str| s.green(),
            };

            println!(
                "{:<3} {:<25} {}",
                t.id.to_string().dimmed(),
                status_color(&t.title),
                due_str
            );
        }
    }

    println!();
    Ok(())
}

pub fn start_task(id: usize) -> Result<()> {
    let mut tasks = load_tasks()?;
    if let Some(task) = tasks.iter_mut().find(|t| t.id == id) {
        task.status = Status::Started;
        println!("{}", format!("🚀 Tâche {} démarrée: {}", id, task.title).blue());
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
        println!("{}", "🧹 Aucune tâche à nettoyer !".blue());
        return Ok(());
    }
    for (new_id, task) in active_tasks.iter_mut().enumerate() {
        task.id = new_id + 1;
    }

    // Sauvegarde
    save_tasks(&active_tasks)?;
    println!("{}", format!("🧼 Nettoyage terminé. Tâches restantes : {}", active_tasks.len()).blue());
    Ok(())
}

pub fn done_task(id: usize) -> Result<()> {
    let mut tasks = load_tasks()?; // ✅
    if let Some(task) = tasks.iter_mut().find(|t| t.id == id) {
        task.status = Status::Done;
        println!("{}", format!("✅ Tâche {} terminée: {}", id, task.title).green());
        save_tasks(&tasks)?; // ✅
        Ok(())
    } else {
        Err(TodoError::NotFound(id)) // ✅ pas de ; ici sinon tu perds l’erreur
    }
}



pub fn export_tasks(format: &str) -> Result<()> {
    let tasks = load_tasks()?;
    if tasks.is_empty() {
        println!("{}", "📭 Aucune tâche à exporter.".dimmed());
        return Ok(());
    }

    match format {
        "markdown" => export_markdown(&tasks),
        "csv" => export_csv(&tasks),
        _ => Err(TodoError::InvalidInput(format.to_string())),
    }
}

fn export_markdown(tasks: &[Task]) -> Result<()> {
    let mut file = File::create("todo_export.md")?;
    writeln!(file, "# 📋 Liste des tâches")?;
    writeln!(file, "| ID | Statut | Tâche | Échéance |")?;
    writeln!(file, "|----|---------|--------|-----------|")?;

    for t in tasks {
        let status = match t.status {
            Status::Todo => "📝 À faire",
            Status::Started => "🚀 En cours",
            Status::Done => "✅ Terminée",
        };

        let due_str = if let Some(d) = t.due_date {
            format!("{:02}/{:02}/{}", d.day(), d.month(), d.year())
        } else {
            "-".to_string()
        };

        writeln!(
            file,
            "| {} | {} | {} | {} |",
            t.id, status, t.title.replace("|", "\\|"), due_str
        )?;
    }

    println!("✅ Export Markdown créé : todo_export.md");
    Ok(())
}

fn export_csv(tasks: &[Task]) -> Result<()> {
    let mut file = File::create("todo_export.csv")?;
    writeln!(file, "id,status,title,due_date")?;

    for t in tasks {
        let status = match t.status {
            Status::Todo => "Todo",
            Status::Started => "Started",
            Status::Done => "Done",
        };

        let due_str = if let Some(d) = t.due_date {
            format!("{:02}/{:02}/{}", d.day(), d.month(), d.year())
        } else {
            "".to_string()
        };

        writeln!(
            file,
            "{},{},\"{}\",{}",
            t.id,
            status,
            t.title.replace("\"", "\"\""),
            due_str
        )?;
    }

    println!("✅ Export CSV créé : todo_export.csv");
    Ok(())
}

