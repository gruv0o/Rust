mod structs;

use std::env;
use std::fs;
use structs::Task;
use std::path::Path;
use serde_json;

fn main() {
    let mut tasks = load_from_file();
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        print_usage();
        return;
    }

    let command = &args[1];

    match command.as_str() {
        "add" => handle_add_note(&args, &mut tasks),
        "show" => handle_show_notes(&tasks),
        "erase" => handle_erase_note(&args, &mut tasks),
        "edit" => handle_edit_note(&args, &mut tasks),
        "done" => handle_done_note(&args, &mut tasks),
        _ => {
            println!("Commande inconnue: '{}'", command);
            print_usage();
        }
    }
}

fn print_usage() {
    println!("Usage: todo <command> [arguments]");
    println!("Commands:");
    println!("  show");
    println!("  add      <task>");
    println!("  erase    <id>");
    println!("  edit     <id> <new content>");
    println!("  done     <id>");
}

fn handle_add_note(args: &[String], tasks: &mut Vec<Task>) {
    if args.len() < 3 {
        println!("Command 'add' require at least one argument!");
        return;
    }
    let task_content = &args[2..].join(" ");
    let task = Task::new(1, task_content.to_string());
    println!("Création de la tache {}:'{}' (Done={})", task.id, task.content, task.done);
    tasks.push(task);
    save_to_file(tasks);
    handle_show_notes(tasks);
}

fn handle_show_notes(tasks: &Vec<Task>) {
    for task in tasks {
        println!("{} | {} | {}", task.id, task.content, if task.done { "✅" } else { "⛔" } )
    }
}

fn handle_erase_note(args: &[String], tasks: &mut Vec<Task>) {
    if args.len() < 3 {
        println!("Command 'erase' require at least one argument!");
        return;
    }

    let id: usize = match args[2].parse(){
        Ok(n) => n,
        Err(_) => {
            print!("Aucune tache avec l'id: {}", args[2]);
            return;
        }
    };

    if id == 0 || id > tasks.len() {
        println!("Aucune tache avec l'idi: {}", id);
        return;
    }

    tasks.remove(id -1);

    save_to_file(tasks);
    handle_show_notes(tasks);
}

fn handle_done_note(args: &[String], tasks: &mut Vec<Task>) {
    if args.len() < 3 {
        println!("Command 'done' require at least one argument!");
        return;
    }

    let id: usize = match args[2].parse(){
        Ok(n) => n,
        Err(_) => {
            print!("Aucune tache avec l'id: {}", args[2]);
            return;
        }
    };

    if id == 0 || id > tasks.len() {
        println!("Aucune tache avec l'idi: {}", id);
        return;
    }

    let task = &mut tasks[id - 1];
    task.done = true;

    save_to_file(tasks);
    handle_show_notes(tasks);
}

fn handle_edit_note(args: &[String], tasks: &mut Vec<Task>) {
    if args.len() < 3 {
        println!("Command 'edit' require at least one argument!");
        return;
    }

    let id: usize = match args[2].parse(){
        Ok(n) => n,
        Err(_) => {
            print!("Aucune tache avec l'id: {}", args[2]);
            return;
        }
    };

    if id == 0 || id > tasks.len() {
        println!("Aucune tache avec l'idi: {}", id);
        return;
    }

    let task = &mut tasks[id - 1];
    let new_content = args[3..].join(" ").clone();
    task.content = new_content;

    save_to_file(tasks);
    handle_show_notes(tasks);
}

fn load_from_file() -> Vec<Task> {
    let path = "tasks.json";

    if !Path::new(path).exists(){
        return Vec::new();
    }

    let data = match fs::read_to_string(path) {
        Ok(content) => content,
        Err(err) => {
            eprintln!("Erreur de lecture de {}: {}", path, err);
            return Vec::new();
        }
    };

    match serde_json::from_str::<Vec<Task>>(&data) {
        Ok(tasks) => tasks,
        Err(err) => {
            eprintln!("Erreur de parsing JSON dans {}: {}", path, err);
            return Vec::new();
        }
    }
}

fn save_to_file(tasks: &mut Vec<Task>) {
    for (index, task) in tasks.iter_mut().enumerate() {
        task.id = (index as u32) + 1;
    }


    let data = match serde_json::to_string_pretty(tasks) {
        Ok(json) => json,
        Err(err) => {
            eprintln!("Erreur de sérialisation JSON: {}", err);
            return;
        }
    };

    if let Err(err) = fs::write("tasks.json", data) {
        eprintln!("Erreur dans l'écriture dans tasks.json: {}", err)
    }
}

