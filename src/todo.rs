use crate::models::{Task, TaskStatus, TodoList};

pub fn add_task(todo: &mut TodoList, title: String) {
    let task = Task {
        id: todo.next_id,
        title: title,
        status: TaskStatus::Pending,
    };

    todo.tasks.push(task);
    todo.next_id += 1;
}
pub fn list_tasks(todo: &TodoList) {
    for task in &todo.tasks {
        println!(
            "ID: {} | Title: {} | Status: {:?}",
            task.id,
            task.title,
            task.status
        );
    }
}
pub fn delete_task(todo: &mut TodoList, id: u32) -> bool {
    let position = todo.tasks.iter().position(|task| task.id == id);

    match position {
        Some(index) => {
            todo.tasks.remove(index);
            true
        }
        None => false,
    }
}
pub fn complete_task(todo: &mut TodoList, id: u32) -> bool {
    if let Some(task) = todo.tasks.iter_mut().find(|task| task.id == id) {
        task.status = TaskStatus::Completed;
        true
    } else {
        false
    }
}
pub fn undo_complete(todo: &mut TodoList, id: u32) -> bool {
    if let Some(task) = todo.tasks.iter_mut().find(|task| task.id == id) {
        task.status = TaskStatus::Pending;
        true
    } else {
        false
    }
}