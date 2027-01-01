use crate::models::{Task, TaskStatus, TodoList};

pub fn add_task(todo: &mut TodoList, title: String) -> Task {
    let task = Task {
        id: todo.next_id,
        title,
        status: TaskStatus::Pending,
    };

    todo.tasks.push(Task {
        id: task.id,
        title: task.title.clone(),
        status: TaskStatus::Pending,
    });

    todo.next_id += 1;

    task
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
pub fn delete_task(todo: &mut TodoList, id: u32) -> Option<(Task, usize)> {
    let position = todo.tasks.iter().position(|task| task.id == id);

    match position {
        Some(index) => {
            let deleted_task = todo.tasks.remove(index);
            Some((deleted_task, index))
        }
        None => None,
    }
}
pub fn complete_task(todo: &mut TodoList, id: u32) -> Option<Task> {
    if let Some(task) = todo.tasks.iter_mut().find(|task| task.id == id) {
        if matches!(&task.status, TaskStatus::Completed) {
            return None;
        }

        let old_task = Task {
            id: task.id,
            title: task.title.clone(),
            status: TaskStatus::Pending,
        };

        task.status = TaskStatus::Completed;

        Some(old_task)
    } else {
        None
    }
}
pub fn undo_complete(todo: &mut TodoList, id: u32) -> Option<Task> {
    if let Some(task) = todo.tasks.iter_mut().find(|task| task.id == id) {
        if matches!(&task.status, TaskStatus::Pending) {
            return None;
        }

        let old_task = Task {
            id: task.id,
            title: task.title.clone(),
            status: TaskStatus::Completed,
        };

        task.status = TaskStatus::Pending;

        Some(old_task)
    } else {
        None
    }
}