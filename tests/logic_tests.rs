use std::fs;
use tempfile::tempdir;
use chrono::NaiveDate;
use todo_rust::{
    logic,
    todo::{Task, Status},
};

/// 🔧 Helper : écrit des tâches dans le fichier JSON
fn write_tasks(path: &str, tasks: &[Task]) {
    let json = serde_json::to_string_pretty(tasks).unwrap();
    fs::write(path, json).unwrap();
}

/// 🔧 Helper : lit les tâches depuis le fichier JSON
fn read_tasks(path: &str) -> Vec<Task> {
    let data = fs::read_to_string(path).unwrap();
    serde_json::from_str::<Vec<Task>>(&data).unwrap()
}

/// 🔧 Helper : configure un environnement de test isolé
fn setup_test_env() -> String {
    let dir = tempdir().unwrap();
    let file = dir.path().join("todo.json");
    let path = file.to_str().unwrap().to_string();

    // Fichier vide
    fs::write(&path, "[]").unwrap();

    // On force le fichier de prod à pointer vers celui-ci
    fs::copy(&path, "todo.json").unwrap();

    path
}

#[test]
fn test_add_task_creates_new_task_with_due_date() {
    let path = setup_test_env();

    // Date d’échéance valide
    logic::add_task("faire les courses".into(), Some("2025-12-01".into())).unwrap();

    let tasks = read_tasks(&path);
    assert_eq!(tasks.len(), 1);
    assert_eq!(tasks[0].title, "faire les courses");
    assert_eq!(tasks[0].status, Status::Todo);
    assert_eq!(tasks[0].due_date, Some(NaiveDate::from_ymd_opt(2025, 12, 1).unwrap()));
}

#[test]
fn test_add_task_with_invalid_due_date_is_ignored() {
    let path = setup_test_env();

    logic::add_task("nettoyer le garage".into(), Some("mauvaise-date".into())).unwrap();

    let tasks = read_tasks(&path);
    assert_eq!(tasks.len(), 1);
    assert_eq!(tasks[0].due_date, None);
}

#[test]
fn test_done_task_marks_as_done() {
    let path = setup_test_env();

    let tasks = vec![Task {
        id: 1,
        title: "tester done".into(),
        status: Status::Todo,
        due_date: None,
    }];
    write_tasks(&path, &tasks);

    logic::done_task(1).unwrap();

    let tasks = read_tasks(&path);
    assert_eq!(tasks[0].status, Status::Done);
}

#[test]
fn test_clean_tasks_removes_done_and_reindexes() {
    let path = setup_test_env();

    let tasks = vec![
        Task { id: 1, title: "A".into(), status: Status::Done, due_date: None },
        Task { id: 2, title: "B".into(), status: Status::Todo, due_date: None },
        Task { id: 3, title: "C".into(), status: Status::Started, due_date: None },
    ];
    write_tasks(&path, &tasks);

    logic::clean_tasks().unwrap();

    let new_tasks = read_tasks(&path);
    assert_eq!(new_tasks.len(), 2);
    assert_eq!(new_tasks[0].id, 1);
    assert_eq!(new_tasks[1].id, 2);
    assert_eq!(new_tasks[0].title, "B");
}

#[test]
fn test_add_task_without_due_date() {
    let path = setup_test_env();

    logic::add_task("laver la voiture".into(), None).unwrap();

    let tasks = read_tasks(&path);
    assert_eq!(tasks.len(), 1);
    assert_eq!(tasks[0].due_date, None);
}
