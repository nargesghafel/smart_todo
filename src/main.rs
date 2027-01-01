mod models;
mod todo;
mod history;
mod state;
mod tools;
mod ai;

use std::io::{self, Write};
use std::sync::{Arc, Mutex};

use crate::state::AppState;
use dotenvy::dotenv;

#[tokio::main]
async fn main() {
    dotenv().ok();

    let state = Arc::new(Mutex::new(AppState::new()));

    println!("Welcome to Smart Todo List!");
    println!("You can enter your tasks in natural language.");
    println!("Type 'exit' to quit.\n");

    loop {
        print!("You: ");
        io::stdout().flush().unwrap();

        let mut user_input = String::new();

        io::stdin()
            .read_line(&mut user_input)
            .expect("Failed to read input");

        let user_input = user_input.trim();

        if user_input.eq_ignore_ascii_case("exit") {
            println!("Goodbye!");
            break;
        }

        if user_input.is_empty() {
            continue;
        }

        match ai::ask_ai(Arc::clone(&state), user_input).await {
            Ok(response) => {
                println!("AI: {}\n", response);
            }
            Err(error) => {
                println!("Error: {}\n", error);
            }
        }
    }
}