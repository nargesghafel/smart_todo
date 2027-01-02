use std::sync::{Arc, Mutex};

use serde::Deserialize;
use serde_json::json;

use rig::tool::{Tool, ToolContext};

use crate::history::Action;
use crate::state::AppState;
use crate::todo::add_task;
use crate::todo::complete_task;
use crate::todo::delete_task;
use crate::todo::undo_complete;

#[derive(Deserialize)]
pub struct AddTaskArgs {
    pub title: String,
}

pub struct AddTaskTool {
    pub state: Arc<Mutex<AppState>>,
}

impl Tool for AddTaskTool {
    const NAME: &'static str = "add_task";

    type Args = AddTaskArgs;
    type Output = String;
    type Error = std::io::Error;

    fn description(&self) -> String {
        "Add a new task to the user's todo list using its title.".to_string()
    }

    fn parameters(&self) -> serde_json::Value {
        json!({
            "type": "object",
            "properties": {
                "title": {
                    "type": "string",
                    "description": "The title of the new task"
                }
            },
            "required": ["title"]
        })
    }

    async fn call(
        &self,
        _context: &mut ToolContext,
        args: Self::Args,
    ) -> Result<Self::Output, Self::Error> {
        let mut state = self
            .state
            .lock()
            .map_err(|_| std::io::Error::other("AppState lock failed"))?;

        let task = add_task(&mut state.todo, args.title);

        let task_id = task.id;

        state.history.add_action(Action::Add(task));

        Ok(format!("Task {} added successfully.", task_id))
    }
}
#[derive(Deserialize)]
pub struct ListTasksArgs {}

pub struct ListTasksTool {
    pub state: Arc<Mutex<AppState>>,
}

impl Tool for ListTasksTool {
    const NAME: &'static str = "list_tasks";

    type Args = ListTasksArgs;
    type Output = String;
    type Error = std::io::Error;

    fn description(&self) -> String {
        "Show all tasks in the user's todo list, including their IDs, titles, and statuses."
            .to_string()
    }

    fn parameters(&self) -> serde_json::Value {
        json!({
            "type": "object",
            "properties": {},
            "required": []
        })
    }

    async fn call(
        &self,
        _context: &mut ToolContext,
        _args: Self::Args,
    ) -> Result<Self::Output, Self::Error> {
        let state = self
            .state
            .lock()
            .map_err(|_| std::io::Error::other("AppState lock failed"))?;

        if state.todo.tasks.is_empty() {
            return Ok("The task list is empty.".to_string());
        }

        let mut result = String::new();

        for task in &state.todo.tasks {
            result.push_str(&format!(
                "ID: {} | Title: {} | Status: {:?}\n",
                task.id, task.title, task.status
            ));
        }

        Ok(result)
    }
}
#[derive(Deserialize)]
pub struct CompleteTaskArgs {
    pub id: u32,
}

pub struct CompleteTaskTool {
    pub state: Arc<Mutex<AppState>>,
}

impl Tool for CompleteTaskTool {
    const NAME: &'static str = "complete_task";

    type Args = CompleteTaskArgs;
    type Output = String;
    type Error = std::io::Error;

    fn description(&self) -> String {
        "Mark a pending task as completed using its ID.".to_string()
    }

    fn parameters(&self) -> serde_json::Value {
        json!({
            "type": "object",
            "properties": {
                "id": {
                    "type": "integer",
                    "description": "The ID of the task to complete"
                }
            },
            "required": ["id"]
        })
    }

    async fn call(
        &self,
        _context: &mut ToolContext,
        args: Self::Args,
    ) -> Result<Self::Output, Self::Error> {
        let mut state = self
            .state
            .lock()
            .map_err(|_| std::io::Error::other("AppState lock failed"))?;

        match complete_task(&mut state.todo, args.id) {
            Some(old_task) => {
                state.history.add_action(Action::Complete(old_task));

                Ok(format!("Task {} marked as completed.", args.id))
            }
            None => Ok(format!(
                "Task {} was not found or is already completed.",
                args.id
            )),
        }
    }
}
#[derive(Deserialize)]
pub struct UndoCompleteArgs {
    pub id: u32,
}

pub struct UndoCompleteTool {
    pub state: Arc<Mutex<AppState>>,
}

impl Tool for UndoCompleteTool {
    const NAME: &'static str = "undo_complete";

    type Args = UndoCompleteArgs;
    type Output = String;
    type Error = std::io::Error;

    fn description(&self) -> String {
        "Undo the completion of a task and return it to pending status using its ID.".to_string()
    }

    fn parameters(&self) -> serde_json::Value {
        json!({
            "type": "object",
            "properties": {
                "id": {
                    "type": "integer",
                    "description": "The ID of the completed task"
                }
            },
            "required": ["id"]
        })
    }

    async fn call(
        &self,
        _context: &mut ToolContext,
        args: Self::Args,
    ) -> Result<Self::Output, Self::Error> {
        let mut state = self
            .state
            .lock()
            .map_err(|_| std::io::Error::other("AppState lock failed"))?;

        match undo_complete(&mut state.todo, args.id) {
            Some(old_task) => {
                state.history.add_action(Action::UndoComplete(old_task));

                Ok(format!("Task {} returned to pending status.", args.id))
            }
            None => Ok(format!(
                "Task {} was not found or is already pending.",
                args.id
            )),
        }
    }
}
#[derive(Deserialize)]
pub struct DeleteTaskArgs {
    pub id: u32,
}

pub struct DeleteTaskTool {
    pub state: Arc<Mutex<AppState>>,
}

impl Tool for DeleteTaskTool {
    const NAME: &'static str = "delete_task";

    type Args = DeleteTaskArgs;
    type Output = String;
    type Error = std::io::Error;

    fn description(&self) -> String {
        "Delete a task by its ID. Always ask the user for confirmation before deleting.".to_string()
    }

    fn parameters(&self) -> serde_json::Value {
        json!({
            "type": "object",
            "properties": {
                "id": {
                    "type": "integer",
                    "description": "The ID of the task to delete"
                }
            },
            "required": ["id"]
        })
    }

    async fn call(
        &self,
        _context: &mut ToolContext,
        args: Self::Args,
    ) -> Result<Self::Output, Self::Error> {
        use std::io::{self, Write};

        print!("Are you sure? (y/N): ");
        io::stdout().flush()?;
        let mut confirmation = String::new();

        match io::stdin().read_line(&mut confirmation) {
            Ok(0) => {
                return Ok("Deletion cancelled.".to_string());
            }
            Ok(_) => {}
            Err(_) => {
                return Ok("Could not read confirmation. Deletion cancelled.".to_string());
            }
        }

        if !matches!(confirmation.trim(), "y" | "Y") {
            return Ok("Deletion cancelled.".to_string());
        }

        let mut state = self
            .state
            .lock()
            .map_err(|_| std::io::Error::other("AppState lock failed"))?;

        match delete_task(&mut state.todo, args.id) {
            Some((deleted_task, index)) => {
                state
                    .history
                    .add_action(Action::Delete(deleted_task, index));

                Ok(format!("Task {} deleted successfully.", args.id))
            }
            None => Ok(format!("Task {} was not found.", args.id)),
        }
    }
}
#[derive(Deserialize)]
pub struct UndoArgs {}
pub struct UndoTool {
    pub state: Arc<Mutex<AppState>>,
}
impl Tool for UndoTool {
    const NAME: &'static str = "undo";

    type Args = UndoArgs;
    type Output = String;
    type Error = std::io::Error;

    fn description(&self) -> String {
        "Undo the most recent change to the todo list.".to_string()
    }

    fn parameters(&self) -> serde_json::Value {
        json!({
            "type": "object",
            "properties": {},
            "required": []
        })
    }
    async fn call(
        &self,
        _context: &mut ToolContext,
        _args: Self::Args,
    ) -> Result<Self::Output, Self::Error> {
        let mut state = self
            .state
            .lock()
            .map_err(|_| std::io::Error::other("AppState lock failed"))?;

        let AppState { todo, history } = &mut *state;

        if history.undo(todo) {
            Ok("The last action was undone successfully.".to_string())
        } else {
            Ok("There is no action to undo.".to_string())
        }
    }
}
