use std::env;
use std::error::Error;
use std::sync::{Arc, Mutex};

use rig::prelude::*;
use rig::providers::openai::OpenAI;

use crate::state::AppState;
use crate::tools::{
    AddTaskTool, CompleteTaskTool, DeleteTaskTool, ListTasksTool, UndoCompleteTool, UndoTool,
};

pub async fn ask_ai(
    state: Arc<Mutex<AppState>>,
    user_input: &str,
) -> Result<String, Box<dyn Error>> {
    let tasks_context = {
        let state = state
            .lock()
            .map_err(|_| std::io::Error::other("AppState lock failed"))?;

        if state.todo.tasks.is_empty() {
            "The task list is currently empty.".to_string()
        } else {
            state
                .todo
                .tasks
                .iter()
                .map(|task| {
                    format!(
                        "ID: {}, Title: {}, Status: {:?}",
                        task.id, task.title, task.status
                    )
                })
                .collect::<Vec<String>>()
                .join("\n")
        }
    };

    let model_name = env::var("OPENAI_MODEL")?;

    let client = OpenAI::from_env()?;

    let agent = AgentBuilder::new(client.chat(model_name))
        .preamble(
            "You are a smart todo list assistant. \
     Use the available tools to manage the user's tasks. \
     Always use tools when a task operation is requested. \
     The current todo list is provided in the user's message. \
     Use its IDs to identify the correct tasks. \
     Never invent task IDs. \
     When the user requests deletion, call the delete_task tool immediately. \
     Do not ask for deletion confirmation yourself. \
     The delete_task tool handles confirmation directly. \
     When the user asks to undo the last change, call the undo tool immediately. \
     If the user requests multiple task operations, execute all required tools.",
        )
        .tool(AddTaskTool {
            state: Arc::clone(&state),
        })
        .tool(ListTasksTool {
            state: Arc::clone(&state),
        })
        .tool(CompleteTaskTool {
            state: Arc::clone(&state),
        })
        .tool(UndoCompleteTool {
            state: Arc::clone(&state),
        })
        .tool(DeleteTaskTool {
            state: Arc::clone(&state),
        })
        .tool(UndoTool {
            state: Arc::clone(&state),
        })
        .build();

    let response = agent
        .prompt(&format!(
            "Current todo list:\n{}\n\nUser request: {}",
            tasks_context, user_input
        ))
        .max_turns(5)
        .await?;

    Ok(response.output().to_string())
}
