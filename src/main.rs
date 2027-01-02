mod ai;
mod history;
mod models;
mod state;
mod todo;
mod tools;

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
        if let Err(error) = io::stdout().flush() {
            eprintln!("Failed to flush output: {error}");
            continue;
        }

        let mut user_input = String::new();
        match io::stdin().read_line(&mut user_input) {
            Ok(0) => {
                println!("Input closed. Goodbye!");
                break;
            }
            Ok(_) => {}
            Err(error) => {
                eprintln!("Failed to read input: {error}");
                continue;
            }
        }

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
