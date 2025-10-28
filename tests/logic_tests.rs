use std::{fs, path::Path};
use tempfile::tempdir;

use todo_rust::{logic, todo::{Task, Status}};

fn backup_original() {
    let src = Path::new("todo.json");
    if src.exists() {
        fs::copy(src, "todo.json.bkp").expect("❌ Impossible de sauvegarder le fichier original");
    }
}

fn restore_original() {
    let backup = Path::new("todo.json.bkp");
    if backup.exists() {
        fs::copy(backup, "todo.json").expect("❌ Impossible de restaurer le fichier original");
        fs::remove_file(backup).ok();
    }
}

/// Helper : écrit des tâches JSON dans le fichier courant
fn write_tasks(path: &str, tasks: &[Task]) {
    let json = serde_json::to_string_pretty(tasks).unwrap();
    fs::write(path, json).unwrap();
}

/// Helper : lit les tâches du fichier courant
fn read_tasks(path: &str) -> Vec<Task> {
    let data = fs::read_to_string(path).unwrap();
    serde_json::from_str::<Vec<Task>>(&data).unwrap()
}

#[test]
fn test_add_task_creates_new_task() {
    backup_original(); // 👈 avant tout
    fs::write("todo.json", "[]").unwrap();

    logic::add_task("faire les courses".into()).unwrap();

    let tasks = read_tasks("todo.json");
    assert_eq!(tasks.len(), 1);
    assert_eq!(tasks[0].title, "faire les courses");
    assert_eq!(tasks[0].status, Status::Todo);

    restore_original(); // 👈 après le test
}

#[test]
fn test_done_task_marks_as_done() {
    backup_original();
    let tasks = vec![Task { id: 1, title: "tester done".into(), status: Status::Todo }];
    write_tasks("todo.json", &tasks);

    logic::done_task(1).unwrap();

    let tasks = read_tasks("todo.json");
    assert_eq!(tasks[0].status, Status::Done);

    restore_original();
}

#[test]
fn test_done_task_returns_error_if_not_found() {
    backup_original();
    let tasks = vec![Task { id: 1, title: "une seule tâche".into(), status: Status::Todo }];
    write_tasks("todo.json", &tasks);

    let result = logic::done_task(42);
    assert!(result.is_err());

    restore_original();
}

#[test]
fn test_clean_tasks_removes_done_and_reindexes() {
    backup_original();
    let tasks = vec![
        Task { id: 1, title: "A".into(), status: Status::Done },
        Task { id: 2, title: "B".into(), status: Status::Todo },
        Task { id: 3, title: "C".into(), status: Status::Started },
    ];
    write_tasks("todo.json", &tasks);

    logic::clean_tasks().unwrap();

    let new_tasks = read_tasks("todo.json");
    assert_eq!(new_tasks.len(), 2);
    assert_eq!(new_tasks[0].id, 1);
    assert_eq!(new_tasks[1].id, 2);
    assert_eq!(new_tasks[0].title, "B");

    restore_original();
}
