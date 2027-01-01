use crate::models::TodoList;
use crate::history::History;

pub struct AppState {
    pub todo: TodoList,
    pub history: History,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            todo: TodoList {
                tasks: Vec::new(),
                next_id: 1,
            },
            history: History::new(),
        }
    }
}