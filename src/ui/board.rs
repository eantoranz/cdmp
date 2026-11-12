/*
 * Copyright 2026 Edmundo Carmona Antoranz
 * Released under the terms of GPLv3
 *
 * Released as part of cdmp
 */
use crate::ui::terminal;
use std::io::{Write, stdout};
use std::sync::{Arc, Mutex};

pub struct Board {}

impl Board {
    pub fn new() -> Arc<Mutex<Board>> {
        Arc::new(Mutex::new(Board {}))
    }

    fn write_raw(&mut self, message: &str) {
        // we write on the line that is the prompt at the time
        print!("\r{}", message);
        terminal::clear_line_to_the_right();
        println!();
        stdout().flush().unwrap()
    }

    pub fn write(&mut self, message: &str) -> () {
        self.write_raw(message);
    }

    pub fn write_error(&mut self, message: &str) -> () {
        self.write_raw(format!("error: {}", message).as_str());
    }
}

pub fn write(board: &Arc<Mutex<Board>>, message: &str) -> () {
    board.lock().unwrap().write(&message);
}

pub fn write_error(board: &Arc<Mutex<Board>>, message: &str) -> () {
    board.lock().unwrap().write_error(&message);
}
