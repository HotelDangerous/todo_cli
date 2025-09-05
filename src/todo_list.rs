use crate::task::Task;
use serde::{Serialize, Deserialize};
use serde_json;
use std::fs::File;
use std::io::{self, BufReader, BufWriter};

#[derive(Serialize, Deserialize, Debug)]
pub struct TodoList {
    pub tasks: Vec<Task>,
}

impl TodoList {
    pub fn new() -> Self {
        Self { tasks: vec![] }
    }

    pub fn add(&mut self, task: Task) {
        self.tasks.push(task);
    }

    pub fn mark_complete(&mut self, index: usize) {
        if let Some(task) = self.tasks.get_mut(index) {
            task.mark_done(); // call the Task method here
        } else {
            println!("No task with that number.");
        }
    }

    pub fn mark_incomplete(&mut self, index: usize) {
        if let Some(task) = self.tasks.get_mut(index) {
            task.mark_incomplete(); // call the Task method here
        } else {
            println!("No task with that number.");
        }
    }

    pub fn list(&self) {
        for (i, task) in self.tasks.iter().enumerate() {
            let status = if task.done { "✓" } else { " " };
            println!("{}: [{}] {}", i + 1, status, task.description);
        }
    }

    pub fn save(&self, filename: &str) -> io::Result<()> {
        let file = File::create(filename)?;
        let writer = BufWriter::new(file);
        serde_json::to_writer(writer, &self)?;
        Ok(())
    }

    pub fn load(filename: &str) -> io::Result<Self> {
        let file = File::open(filename)?;
        let reader = BufReader::new(file);
        let todo_list = serde_json::from_reader(reader)?;
        Ok(todo_list)
    }

    pub fn delete(&mut self, index: usize) -> Option<&'static str>{
        match self.tasks.get(index) {
            Some(task_num) => {
                if task_num.done {
                    self.tasks.remove(index);
                    None
                } else {
                    Some("Tasks must be checked before they can be deleted.")
                }
            }
            None => {
                Some("Can't delete out of range task(s).")
            }
        }
    }
}

