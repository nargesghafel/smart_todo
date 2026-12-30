mod models;
mod todo;
mod history;

use models::TodoList;
use history::History;
use history::Action;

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

    // Create history
    let mut history = History::new();

    let task1 = add_task(&mut todo, String::from("Learn Rust"));
    history.add_action(Action::Add(task1));

    let task2 = add_task(&mut todo, String::from("Learn Python"));
    history.add_action(Action::Add(task2));

    let task3 = add_task(&mut todo, String::from("Read a book"));
    history.add_action(Action::Add(task3));

    println!("Initial tasks:");
    list_tasks(&todo);

    

   let result = complete_task(&mut todo, 2);

    match result {
    Some(old_task) => {
        history.add_action(Action::Complete(old_task));
        println!("\nTask completed successfully!");
    }
    None => {
        println!("\nTask not found!");
    }
}

    println!("\nTasks after completing:");
    list_tasks(&todo);

    let undo_result = undo_complete(&mut todo, 2);

    match undo_result {
    Some(old_task) => {
        history.add_action(Action::UndoComplete(old_task));
        println!("\nTask completion undone successfully!");
    }
    None => {
        println!("\nTask not found!");
    }
    }

    println!("\nTasks after undo complete:");
    list_tasks(&todo);



    let delete_result = delete_task(&mut todo, 1);

    match delete_result {
    Some((deleted_task, index)) => {
        history.add_action(Action::Delete(deleted_task, index));
        println!("\nTask deleted successfully!");
    }
    None => {
        println!("\nTask not found!");
    }
}
}