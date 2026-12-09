use std::io;
use std::fs;

fn print_tasks(tasks: &Vec<String>) {

    if tasks.is_empty() {
        println!("No tasks yet\n")
    }

    for (i, task) in tasks.iter().enumerate() {

        println!("{}. {}", i+1, task)

    }
    println!()

}

fn add_task(tasks: &mut Vec<String>, text: &str) {

    tasks.push(String::from(text))

}

fn remove_task(tasks: &mut Vec<String>, index: usize) -> Result<String, String> {

    if index >= tasks.len() {
        
        return Err(format!("no task at position {}", index+1))

    }

    return Ok(tasks.remove(index))
}

fn save_tasks(tasks: &Vec<String>) -> io::Result<()> {
    let text = tasks.join("\n");
    return fs::write("tasks.txt", text)
}

fn load_tasks() -> Vec<String> {
 
    match fs::read_to_string("tasks.txt") {
        Ok(contents) => return contents.lines().map(String::from).collect(),
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Vec::new(),
        Err(e) => panic!("Couldn't read tasks.txt: {}", e),
    }
}

fn main() {
    let mut tasks = load_tasks();

    println!("To-Do List\n");

    loop {
        println!("Enter your Command (add/list/remove/quit):");

        let mut input = String::new();

        io::stdin().read_line(&mut input).expect("failed to read line\n");

        let input = input.trim();

        if let Some(text) = input.strip_prefix("add ") { // Add Task

            add_task(&mut tasks, text);
            println!("\nAdded: {}\n", text);

            if let Err(msg) = save_tasks(&tasks) {
                println!("Error Saving Task: {}", msg)
            }
            
            continue;
        }

        if let Some(text) = input.strip_prefix("remove ") { // Remove Task

            match text.parse::<usize>() {

                Ok(0) => println!("tasks start at 1"),

                Ok(n) => {

                    match remove_task(&mut tasks, n-1) {

                        Ok(text) => println!("\nRemoved: {}\n", text),
                        Err(msg) => println!("\nError: {}\n", msg),

                    }

                }

                Err(_) => println!("{} isn't a number", text),

            }

            if let Err(msg) = save_tasks(&tasks) {
                println!("Error Saving: {}", msg)
            }

            continue;

        }

        match input {
            "list" => {
                println!();
                print_tasks(&tasks)
            }
            
            "quit" => break,
            _ => println!("\nUnknown Command\n"),
        }

    }
}