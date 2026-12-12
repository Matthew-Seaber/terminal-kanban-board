use std::{fs, path::Path};

use crate::task::{Task};

pub fn save_tasks(tasks: &Vec<Task>) {
    let json = serde_json::to_string_pretty(tasks).expect("Failed to serialise tasks to JSON");

    fs::write("tasks.json", json).expect("Failed to write tasks to tasks.json file");
}

pub fn get_tasks() -> Vec<Task> {
    if !Path::new("tasks.json").exists() {
        return Vec::new();
    }

    let json = fs::read_to_string("tasks.json").expect("Failed to read tasks.json file");

    let tasks: Vec<Task> = serde_json::from_str(&json).expect("Failed to parse JSON save file");

    tasks
}