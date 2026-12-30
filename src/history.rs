use crate::models::Task;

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
}