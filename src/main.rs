use std::{fs::File, io::{BufReader, BufWriter}, task};

const PATH: &str = "tasks.json";

enum TaskStatus {
    ToDo,
    InProgress,
    Done,
}
struct Task {
    id: u32,
    description: String,
    status: TaskStatus,
    createdat: u64,
    updatedat: u64,
}

fn add(name: &str) {
    todo!()
}

fn delete(id: &String) {
    todo!()
}

fn list(id: &String) {
    todo!()
}

fn list_spesifik(arg: TaskStatus) {
    todo!()
}

fn update(id: &String, string: &String) {
    todo!()
}

fn Mark_In_Progress(id: &String) {
    todo!()
}

fn Mark_Done(id: &String) {
    todo!()
}

fn main() {
    let task = std::env::args().nth(1).unwrap();
    let value = std::env::args().nth(2).unwrap();
    let value2 = std::env::args().nth(3).unwrap();

    match task.as_str() {
        "add" => add(&value),
        "delete" => delete(&value),
        "update" => update(&value, &value2),
        "mark-in-progress" => Mark_In_Progress(&value),
        "mark-done" => Mark_Done(&value),
        "list" => list(&value),
        _ => println!("Invalid arguments")
    }
}
