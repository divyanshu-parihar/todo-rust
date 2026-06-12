// steps for implementation
// 1. we need a way to store values
// in-memory + persistent
// cli terminal for updating the values

use std::{env, io::Error, time::Duration};

use crossterm::{
    event::{Event, KeyCode, KeyEventKind, poll, read},
    terminal::{disable_raw_mode, enable_raw_mode},
};

enum TaskStatus {
    PENDING,
    DONE,
}
struct Task {
    data: String,
    status: TaskStatus,
}
struct Todo {
    pub values: Vec<Task>,
    pub current: u64,
}
impl Todo {
    fn new() -> Self {
        return Todo {
            values: Vec::new(),
            current: 0,
        };
    }
    fn add(&mut self, value: String) -> Result<u64, Error> {
        let task = Task {
            data: value,
            status: TaskStatus::PENDING,
        };
        let _ = &self.values.push(task);
        return Ok(self.values.len() as u64);
    }
    fn move_up(&mut self) {
        if self.current != 0 {
            self.current -= 1;
        } else {
            self.current = (self.values.len() - 1) as u64;
        }
    }
    fn move_down(&mut self) {
        self.current += 1;
        if self.current as usize >= self.values.len() {
            self.current = 0;
        }
    }
    fn mark_done(&mut self) {
        let required_index = self.current as usize;
        if let Some(task) = self.values.get_mut(required_index) {
            task.status = TaskStatus::DONE;
        }
    }
    fn mark_undone(&mut self) {
        let required_index = self.current as usize;
        if let Some(task) = self.values.get_mut(required_index) {
            task.status = TaskStatus::PENDING;
        }
    }
    fn change_status(&mut self) {
        let required_index = self.current as usize;
        if let Some(task) = self.values.get_mut(required_index) {
            match task.status {
                TaskStatus::PENDING => {
                    self.mark_done();
                }
                TaskStatus::DONE => {
                    self.mark_undone();
                }
            }
        }
    }
}
fn main() {
    enable_raw_mode().unwrap();
    let mut args: Vec<String> = env::args().collect();

    let no_of_args = args.len();
    let mut store = Todo::new();
    // we need to first save these values to the collection

    if no_of_args > 1 {
        let command = &args[1];
        if command == "add" {
            for task in &args[2..] {
                let result = store.add(String::from(task));
                match result {
                    Ok(_) => {}
                    Err(e) => {
                        eprintln!("Error adding the value {}", e);
                    }
                }
            }
        } else if command == "done" {
            for task in &args[2..] {
                let result = task.parse::<u64>();
                match result {
                    Ok(index) => {
                        store.current = index;
                        store.mark_undone();
                    }
                    Err(_) => {}
                }
            }
            store.current = 0;
        }
    }
    let mut count = 1;
    const FPS: u64 = 60;
    const SLEEP_TIME: u64 = FPS / 60;
    loop {
        print!("\x1B[2J\x1B[1;1H");
        print!("Frame Count: {count}\r\n");

        let mut index = 1;
        for task in &store.values {
            if store.current == index - 1 {
                print!("> ");
            } else {
                print!("  ");
            }
            match task.status {
                TaskStatus::PENDING => {
                    print!("{index}.  🟦 {}\r\n", task.data);
                }
                TaskStatus::DONE => {
                    print!("{index}.  ❇️ {}\r\n", task.data);
                }
            }
            index += 1;
        }
        //        thread::sleep(Duration::from_millis(SLEEP_TIME));
        if poll(Duration::from_millis(SLEEP_TIME)).unwrap() {
            if let Event::Key(key) = read().unwrap() {
                if key.kind == KeyEventKind::Press {
                    match key.code {
                        KeyCode::Up => store.move_up(),
                        KeyCode::Down => store.move_down(),
                        KeyCode::Tab => {
                            store.change_status();
                        }
                        KeyCode::Esc => {
                            break;
                        }

                        _ => {}
                    }
                }
            }
        }
        count += 1;
    }
    // setting the state of the terminal back to what it was;
    disable_raw_mode().unwrap();
}
