mod task;
mod todo_list;

use crossterm::{execute, terminal::{Clear, ClearType}, cursor,};
use crossterm::style::Stylize;
use std::io::{self, stdout, Write};
use task::Task;
use todo_list::TodoList;


fn main() {
    let mut todo_list=TodoList::load("tasks.json").unwrap_or_else(|_| TodoList::new());
    let mut status_message = String::new();
    
    loop {
        clear_screen();
        todo_list.list();


        println!("Enter a command: add | check | uncheck | delete | exit");
        if !status_message.is_empty() {
            println!("{}", status_message.clone().red());
            status_message.clear();
        }
        print!("> ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        let input = input.trim();

        if input.is_empty() {
            continue;  // skip the remainder of the loop
        }

        let mut parts = input.split_whitespace().peekable();
        let command = parts.next().unwrap();

        match command {
            "add" | "a" => {
                let desc = if parts.peek().is_none() {
                    println!("Enter task description");
                    let mut input = String::new();
                    io::stdin().read_line(&mut input).unwrap();
                    input
                } else {
                    parts.collect::<Vec<_>>().join(" ")
                };

                let task = Task::new(desc.trim().to_string());
                todo_list.add(task);
            }
            "check" | "c" => {
                // Collect the task numbers to mark as done
                let indices: Vec<usize> = if parts.peek().is_none() {
                    println!("Enter task number(s) to mark complete:");
                    let mut input = String::new();
                    io::stdin().read_line(&mut input).unwrap();
                    input.trim()
                        .split_whitespace()
                        .filter_map(|s| s.parse::<usize>().ok())
                        .collect()
                } else {
                    parts.filter_map(|s| s.parse::<usize>().ok()).collect()
                };

                // Mark each task as done
                for index in indices {
                    todo_list.mark_complete(index - 1);
                }
            }
            "uncheck" | "u" => {
                // Collect the task numbers to mark as done
                let indices: Vec<usize> = if parts.peek().is_none() {
                    println!("Enter task number(s) to mark incomplete:");
                    let mut input = String::new();
                    io::stdin().read_line(&mut input).unwrap();
                    input.trim()
                        .split_whitespace()
                        .filter_map(|num| num.parse::<usize>().ok())
                        .collect()
                } else {
                    parts.filter_map(|num| num.parse::<usize>().ok()).collect()
                };

                // Mark each task as done
                for index in indices {
                    todo_list.mark_incomplete(index - 1);
                }               
            }
            "delete" | "d" => {
                // Collect the task numbers to delete 
                let mut indices: Vec<usize> = if parts.peek().is_none() {
                    println!("Enter task number(s) to be deleted:");
                    let mut input = String::new();
                    io::stdin().read_line(&mut input).unwrap();
                    input.trim()
                        .split_whitespace()
                        .filter_map(|num| num.parse::<usize>().ok())
                        .collect()
                } else {
                    parts.filter_map(|num| num.parse::<usize>().ok()).collect()
                };

                indices.sort_unstable_by(|a, b| b.cmp(a));
                
                for index in indices {
                    if let Some(message) = todo_list.delete(index-1) {
                        status_message = message.to_string();
                    }
                }
            }
            "exit" | "e" => {
                todo_list.save("tasks.json").unwrap();
                break;
            }
            _ => {
                status_message = "Command not recognized.".to_string();
            }
        }
    }
}


fn clear_screen() {
    let mut out = stdout();
    execute!(stdout(), Clear(ClearType::All), cursor::MoveTo(0,0)).unwrap();
    out.flush().unwrap();
}
