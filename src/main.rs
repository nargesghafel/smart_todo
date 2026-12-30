mod models;
mod todo;

use models::TodoList;
use todo::{
    add_task,
    list_tasks,
    delete_task,
    complete_task,
    undo_complete,
};

fn main() {
    let mut todo = TodoList {
        tasks: Vec::new(),
        next_id: 1,
    };

    // Add tasks
    add_task(&mut todo, String::from("Learn Rust"));
    add_task(&mut todo, String::from("Learn Python"));
    add_task(&mut todo, String::from("Read a book"));

    println!("Initial tasks:");
    list_tasks(&todo);

    // Complete task
    let result = complete_task(&mut todo, 2);

    if result {
        println!("\nTask completed successfully!");
    } else {
        println!("\nTask not found!");
    }

    println!("\nTasks after completing:");
    list_tasks(&todo);

    // Undo complete
    let undo_result = undo_complete(&mut todo, 2);

    if undo_result {
        println!("\nTask completion undone successfully!");
    } else {
        println!("\nTask not found!");
    }

    println!("\nTasks after undo complete:");
    list_tasks(&todo);

    // Delete task
    let delete_result = delete_task(&mut todo, 1);

    if delete_result {
        println!("\nTask deleted successfully!");
    } else {
        println!("\nTask not found!");
    }

    println!("\nFinal tasks:");
    list_tasks(&todo);
}