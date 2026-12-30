mod models;

use models::{Task, TaskStatus, TodoList};

fn main() {
    let mut todo = TodoList {
        tasks: Vec::new(),
        next_id: 1,
    };

    let task = Task {
        id: todo.next_id,
        title: String::from("Learn Rust"),
        status: TaskStatus::Pending,
    };

    todo.tasks.push(task);
    todo.next_id += 1;

    println!("Number of tasks: {}", todo.tasks.len());
}