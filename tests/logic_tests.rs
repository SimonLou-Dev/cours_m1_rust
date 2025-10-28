use chrono::{NaiveDate, Local};
use std::fs;
use std::fs::File;
use std::io::Read;
use std::path::Path;
use rand::Rng;
use todo_rust::logic::*;
use todo_rust::todo::{Task, Status};
use todo_rust::errors::TodoError;



fn setup_test_env() -> u32 {
    // Génère un identifiant aléatoire entre 0 et 9999
    let id: u32 = rand::thread_rng().gen_range(0..10_000);
    let test_path = format!("test_todo_{}.json", id);

    // Supprime d'anciens fichiers éventuels
    let _ = fs::remove_file(&test_path);
    let _ = fs::remove_file(format!("todo_export_{}.csv", id));
    let _ = fs::remove_file(format!("todo_export_{}.md", id));

    // Définit la variable d'environnement utilisée par ton module saver

    unsafe { std::env::set_var("TODO_FILE", &test_path); }

    // Crée un fichier JSON vide et valide
    todo_rust::saver::init_file().expect("init_file() failed");
    id
}

pub fn clean_test_env(id: u32) {
    let files = [
        format!("test_todo_{}.json", id),
        format!("todo_export_{}.csv", id),
        format!("todo_export_{}.md", id),
    ];

    for f in files {
        if Path::new(&f).exists() {
            let _ = fs::remove_file(&f);
            println!("🧹 Fichier supprimé : {}", f);
        }
    }
}

fn create_sample_tasks() -> Vec<Task> {
    vec![
        Task {
            id: 1,
            title: "Acheter du pain".to_string(),
            status: Status::Todo,
            due_date: Some(Local::now().date_naive()),
        },
        Task {
            id: 2,
            title: "Faire du sport".to_string(),
            status: Status::Done,
            due_date: Some(Local::now().date_naive()),
        },
    ]
}

#[test]
fn test_add_task_ok() {
    let testid : u32 = setup_test_env();
    let text = "Nouvelle tâche test".to_string();
    let result = add_task(text.clone(), None);
    println!("Résultat add_task = {:?}", result);

    assert!(result.is_ok());
    clean_test_env(testid);
}

#[test]
fn test_add_task_invalid_date() {
    let testid : u32 = setup_test_env();
    let result = add_task("Tâche invalide".into(), Some("32/13/2020".into()));
    assert!(result.is_ok());
    clean_test_env(testid);
}

#[test]
fn test_calculate_due_date_cases() {
    let today = Local::now().date_naive();

    let r = calculate_due_date(None, &Status::Todo);
    assert_eq!(r, "");

    let past = today - chrono::Duration::days(2);
    let r = calculate_due_date(Some(past), &Status::Todo);
    assert!(r.contains("en retard"));

    let r = calculate_due_date(Some(today), &Status::Todo);
    assert!(r.contains("aujourd’hui"));

    let future = today + chrono::Duration::days(3);
    let r = calculate_due_date(Some(future), &Status::Todo);
    assert!(r.contains("dans 3 j"));
}

#[test]
fn test_done_task_and_start_task() {
    let testid : u32 = setup_test_env();

    let tasks = vec![Task {
        id: 1,
        title: "Test done".into(),
        status: Status::Todo,
        due_date: None,
    }];
    todo_rust::saver::save_tasks(&tasks).unwrap();

    assert!(start_task(1).is_ok());
    assert!(done_task(1).is_ok());

    match done_task(999) {
        Err(TodoError::NotFound(id)) => assert_eq!(id, 999),
        _ => panic!("Devrait renvoyer NotFound"),
    }
    clean_test_env(testid);
}

#[test]
fn test_clean_tasks_removes_done() {
    let testid : u32 = setup_test_env();

    let tasks = vec![
        Task { id: 1, title: "A".to_string(), status: Status::Done, due_date: None },
        Task { id: 2, title: "B".to_string(), status: Status::Todo, due_date: None },
    ];
    todo_rust::saver::save_tasks(&tasks).unwrap();

    assert!(clean_tasks().is_ok());

    let new_tasks = todo_rust::saver::load_tasks().unwrap();
    // ✅ Le premier (Done) est supprimé, il reste le 2
    assert_eq!(new_tasks.len(), 1);
    assert_eq!(new_tasks[0].title, "B");
    clean_test_env(testid);
}

#[test]
fn test_export_markdown_and_csv() {
    let testid : u32 = setup_test_env();

    let tasks = create_sample_tasks();
    todo_rust::saver::save_tasks(&tasks).unwrap();

    export_tasks("markdown").unwrap();
    export_tasks("csv").unwrap();

    let mut md = String::new();
    File::open("todo_export.md").unwrap().read_to_string(&mut md).unwrap();
    assert!(md.contains("# 📋 Liste des tâches"));

    let mut csv = String::new();
    File::open("todo_export.csv").unwrap().read_to_string(&mut csv).unwrap();
    assert!(csv.contains("id,status,title,due_date"));
    clean_test_env(testid);

}
