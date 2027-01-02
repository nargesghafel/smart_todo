#[derive(Debug)]
pub enum TaskStatus {
    Pending,
    Completed,
}
#[derive(Debug)]
pub struct Task {
    pub id: u32,
    pub title: String,
    pub status: TaskStatus,
}
pub struct TodoList {
    pub tasks: Vec<Task>,
    pub next_id: u32,
}
