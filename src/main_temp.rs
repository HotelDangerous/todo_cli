mod task;
mod todo_list;

use crossterm::{execute, terminal::{Clear, ClearType}, cursor,};
use task::Task;
use todo_list::TodoList;
use std::io::{self, stdout, Write};

fn main() {
    let mut todo_list = TodoList::load("tasks.json").unwrap_or_else(|_| TodoList::new());
    let mut status_message = String::new();
    // clear_screen();  // uncomment building release version

    loop {
        
        clear_screen();
        todo_list.list();
        if !status_message.is_empty() {
            println!("{}", status_message);
            status_message.clear();
        }
 
        println!("Enter a command: add | check | uncheck | delete | exit");
        print!("> ");
        io::stdout().flush().unwrap();
        
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        let input = input.trim();

        if input.is_empty() {
            continue;   // skip the remainder of the loop
        }

        let mut parts = input.split_whitespace().peekable();
        let command = parts.next().unwrap();

        match command {
            "add" | "a" => {
                if parts.peek().is_none(){
                    println!("Enter task description:");
                    let mut desc = String::new();
                    io::stdin().read_line(&mut desc).unwrap();
                    let task = Task::new(desc.trim().to_string());
                    todo_list.add(task);
                } else {
                    let desc = String::from(parts.collect::<Vec<_>>().join(" "));
                    let task = Task::new(desc.trim().to_string());
                    todo_list.add(task);
                }
            }
            "check" | "c" => {
                // collect the task numbers to mark as done
                let indices: Vec<usize> = if parts.peek().is_none() {
                    println!("Enter task number(s) to mark as done:")
                    let mut input = String::new();
                    io::stdin().read_line(&mut input).unwrap();
                    input.trim()
                        .split_whitespace()
                        .filter_map(|s| s.parse::<usize>().ok())
                        .collect()
                } else {
                    parts.filter_map(|s| s.parse::<usize>().ok()).collect()
                };

            }
            "uncheck" | "u" => {
                if parts.peek().is_none() {
                    println!("Enter task number to mark as incomplete:");
                    let mut num = String::new();
                    io::stdin().read_line(&mut num).unwrap();
                    if let Ok(index) = num.trim().parse::<usize>() {
                        todo_list.mark_incomplete(index-1);
                    }
                } else {
                    for part in parts {
                        if let Ok(index) = part.trim().parse::<usize>() {
                            todo_list.mark_incomplete(index-1);
                        }
                    }
                }
            }
            "delete" | "d" => {
                if parts.peek().is_none() {
                    println!("Enter task number to delete:");
                    let mut num = String::new();
                    io::stdin().read_line(&mut num).unwrap();
                    if let Ok(index) = num.trim().parse::<usize>() {
                        if todo_list.is_checked(index - 1) {
                            todo_list.delete(index - 1);
                        } else {
                            status_message = "Task must be checked before it can be deleted.".to_string();
                        }
                    } else {
                        status_message = "Invalid task number.".to_string();
                    }
                } else {
                    let mut numbers: Vec<usize> = parts
                        .filter_map(|p| p.parse::<usize>().ok())
                        .collect();
                        
                    numbers.sort_by(|a, b| b.cmp(a));
                    
                    for index in numbers {
                        let result: Option<&'static str> = todo_list.is_checked(index-1);
                        match result {
                            Some(message) => {  // task number exists
                                let result = todo_list.delete(index-1);
                                match result {  // delete failed
                                    Some(message) => { status_message = message.to_string(); },
                                    None => {},
                                }
                            }
                            None => { status_message = "No task with that number.".to_string(); }
                        }
                    }
                }
            }
            "exit" => {
                todo_list.save("tasks.json").unwrap();
                break;
            }
            _ => {
                status_message = "Unknown command.".to_string();
            },
        }
     }
}

fn clear_screen() {
    let mut out = stdout();
    execute!(stdout(), Clear(ClearType::All), cursor::MoveTo(0,0)).unwrap();
    out.flush().unwrap();
}
