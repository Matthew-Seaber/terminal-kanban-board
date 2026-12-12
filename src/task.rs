use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Deserialize, PartialEq, Serialize)]
pub enum Status {
    ToDo,
    InProgress,
    Done,
}

#[derive(Deserialize, Serialize)]
pub struct Task {
    pub id: u16,
    pub title: String,
    pub status: Status,
}