use serde::{Deserialize, Serialize};
use jiff::Timestamp;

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
    pub same_status_since: Timestamp,
}