use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
#[derive(Serialize, Deserialize, Debug, PartialEq)]
pub enum Status {
    Todo,
    Started,
    Done,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Task {
    pub id: usize,
    pub title: String,
    pub status: Status,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub due_date: Option<NaiveDate>, 
}