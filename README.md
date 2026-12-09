# To-Do

A to-do list app for the terminal, written in Rust. Tasks are saved to a plain text file, so they're still there next time you run it.

## Features

- Add, list and remove tasks
- Tasks are saved automatically after every change
- Gives clear messages for bad input (wrong numbers, non-numbers, unknown commands) instead of crashing
- Starts with an empty list on first run, and refuses to overwrite your tasks if the save file exists but can't be read

## Requirements

- [Rust](https://rustup.rs) (installed with `rustup`)

## Running

```
git clone https://github.com/AyaanGoelOfficial/Rust-To-Do-App
cd todo
cargo run
```

To build an optimized executable:

```
cargo build --release
```

The executable will be at `target/release/todo` (or `todo.exe` on Windows).

## Commands

| Command        | What it does                        |
|----------------|-------------------------------------|
| `add <task>`   | Adds a task, e.g. `add buy milk`    |
| `list`         | Shows all tasks, numbered from 1    |
| `remove <n>`   | Removes task number `n`, e.g. `remove 2` |
| `quit`         | Exits the app                       |

## Example

```
To-Do List

Enter your Command (add/list/remove/quit):
add buy milk

Added: buy milk

Enter your Command (add/list/remove/quit):
add learn rust

Added: learn rust

Enter your Command (add/list/remove/quit):
list

1. buy milk
2. learn rust

Enter your Command (add/list/remove/quit):
remove 1

Removed: buy milk
```

## Storage

Tasks are saved to `tasks.txt`, with one task per line, in the folder you run the app from. You can open and edit it in any text editor.

## Built with

- Rust standard library only, no external dependencies
- `std::io` for reading input
- `std::fs` for reading and writing the save file