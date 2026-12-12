#[derive(Clone, Copy, PartialEq)]
pub enum Status {
    ToDo,
    InProgress,
    Done,
}

pub struct Task {
    pub id: u16,
    pub title: String,
    pub status: Status,
}