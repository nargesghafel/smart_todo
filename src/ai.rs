use std::error::Error;
use std::env;
use std::sync::{Arc, Mutex};

use rig::prelude::*;
use rig::providers::openai::OpenAI;

use crate::state::AppState;
use crate::tools::{
    AddTaskTool,
    ListTasksTool,
    CompleteTaskTool,
    UndoCompleteTool,
    DeleteTaskTool,
};


pub async fn ask_ai(
    state: Arc<Mutex<AppState>>,
    user_input: &str,
) -> Result<String, Box<dyn Error>> {

    let model_name = env::var("OPENAI_MODEL")?;

    let client = OpenAI::from_env()?;

    let agent = AgentBuilder::new(client.chat(model_name))
       .preamble(
        "You are a smart todo list assistant. \
        Use the available tools to manage the user's tasks. \
        Always use tools when a task operation is requested. \
         When the user requests deletion, call the delete_task tool immediately. \
         Do not ask for deletion confirmation yourself. \
        The delete_task tool handles confirmation directly."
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
        .build();

    let response = agent
        .prompt(user_input)
        .max_turns(5)
        .await?;

    Ok(response.output().to_string())
}