use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Debug)]
pub struct Task {
    pub description: String,
    pub done: bool,
}

impl Task {
    pub fn new(description: String) -> Self {
        Self { description, done: false }
    }

    pub fn mark_done(&mut self) {
        self.done = true;
    }

    pub fn mark_incomplete(&mut self) {
        self.done = false;
    }
}
