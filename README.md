# Rust CLI Todo List 
A simple command-line todo list application written in Rust. You can **add, check, uncheck** and **delete** tasks with data stored persistently in a JSON file.

## Features
- Add new tasks
- Mark tasks as (in)complete
- Delete tasks 
- Persistent storage (tasks.json)
- Colored status messages for better visibility
- Simple, intuitive commands

## Installation
1. Have [Rust](https://www.rust-lang.org/tools/install) is installed.
2. Clone this repository.
3. Build the project.
4. (Optional) install it globally so you can access it anywhere
```bash
# clone repo
git clone todo_cli
cd todo_cli

# build project
cargo build --release

# (Optional) Install globally 
cargo install --path .
```

## Usage
Run the progam:
- If not installed globally: `cargo run`
- Else: `todo_cli`

## Commands 
|**Command**|**Alias**|**Description**|
|---|---|---|
|`add`|`a`|Add a new task. You can type the description inline or wait to be prompted.|
|`check`|`c`|Mark task(s) as complete. Accepts multiple tasks seperated by spaces.|
|`uncheck`|`u`|Mark task(s) as incomplete. Accepts multiple tasks seperated by spaces.|
|`delete`|`d`|Delete task(s). Accepts multiple tasks seperated by spaces.|
|`exit`|`e`|Save tasks and exit the program.|

## Dependencies
- [crossterm](https://crates.io/crates/crossterm) - terminal control and text coloring

