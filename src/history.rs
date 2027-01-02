use crate::models::{Task, TaskStatus, TodoList};

#[derive(Debug)]
pub enum Action {
    Add(Task),
    Delete(Task, usize),
    Complete(Task),
    UndoComplete(Task),
}

pub struct History {
    pub actions: Vec<Action>,
}

impl History {
    pub fn new() -> Self {
        Self {
            actions: Vec::new(),
        }
    }
    pub fn add_action(&mut self, action: Action) {
        self.actions.push(action);
    }
    pub fn pop_action(&mut self) -> Option<Action> {
        self.actions.pop()
    }
    pub fn undo(&mut self, todo: &mut TodoList) -> bool {
        let action = self.pop_action();

        match action {
            Some(Action::Add(task)) => {
                todo.tasks.retain(|t| t.id != task.id);
                true
            }

            Some(Action::Delete(task, index)) => {
                todo.tasks.insert(index, task);
                true
            }

            Some(Action::Complete(task)) => {
                if let Some(current_task) = todo.tasks.iter_mut().find(|t| t.id == task.id) {
                    current_task.status = TaskStatus::Pending;
                    true
                } else {
                    false
                }
            }

            Some(Action::UndoComplete(task)) => {
                if let Some(current_task) = todo.tasks.iter_mut().find(|t| t.id == task.id) {
                    current_task.status = TaskStatus::Completed;
                    true
                } else {
                    false
                }
            }

            None => false,
        }
    }
}
#[cfg(test)]
mod tests {
    use super::{Action, History};
    use crate::models::{Task, TaskStatus, TodoList};

    fn create_task(id: u32, status: TaskStatus) -> Task {
        Task {
            id,
            title: String::from("Learn Rust"),
            status,
        }
    }

    fn create_todo() -> TodoList {
        TodoList {
            tasks: Vec::new(),
            next_id: 2,
        }
    }

    #[test]
    fn test_undo_add() {
        let mut todo = create_todo();
        let mut history = History::new();

        let task = create_task(1, TaskStatus::Pending);

        todo.tasks.push(create_task(1, TaskStatus::Pending));
        history.add_action(Action::Add(task));

        let result = history.undo(&mut todo);

        assert_eq!(result, true);
        assert_eq!(todo.tasks.len(), 0);
    }

    #[test]
    fn test_undo_delete() {
        let mut todo = create_todo();
        let mut history = History::new();

        let deleted_task = create_task(1, TaskStatus::Pending);

        history.add_action(Action::Delete(deleted_task, 0));

        let result = history.undo(&mut todo);

        assert_eq!(result, true);
        assert_eq!(todo.tasks.len(), 1);
        assert_eq!(todo.tasks[0].id, 1);
    }

    #[test]
    fn test_undo_complete() {
        let mut todo = create_todo();
        let mut history = History::new();

        todo.tasks.push(create_task(1, TaskStatus::Completed));

        let old_task = create_task(1, TaskStatus::Pending);
        history.add_action(Action::Complete(old_task));

        let result = history.undo(&mut todo);

        assert_eq!(result, true);
        assert!(matches!(todo.tasks[0].status, TaskStatus::Pending));
    }

    #[test]
    fn test_undo_undo_complete() {
        let mut todo = create_todo();
        let mut history = History::new();

        todo.tasks.push(create_task(1, TaskStatus::Pending));

        let old_task = create_task(1, TaskStatus::Completed);
        history.add_action(Action::UndoComplete(old_task));

        let result = history.undo(&mut todo);

        assert_eq!(result, true);
        assert!(matches!(todo.tasks[0].status, TaskStatus::Completed));
    }

    #[test]
    fn test_undo_empty_history() {
        let mut todo = create_todo();
        let mut history = History::new();

        let result = history.undo(&mut todo);

        assert_eq!(result, false);
    }
}
