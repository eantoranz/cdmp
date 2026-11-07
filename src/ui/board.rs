/*
 * Copyright 2026 Edmundo Carmona Antoranz
 * Released under the terms of GPLv3
 *
 * Released as part of cdmp
 */
use std::sync::{Arc, Mutex};

pub struct Board {}

impl Board {
    pub fn new() -> Arc<Mutex<Board>> {
        Arc::new(Mutex::new(Board {}))
    }

    pub fn write(&self, message: &str) -> () {
        println!("msg: {}", message); // write to stdout for the time being
    }

    pub fn write_error(&self, message: &str) -> () {
        eprintln!("error: {}", message);
    }
}

pub fn write(board: &Arc<Mutex<Board>>, message: &str) -> () {
    board.lock().unwrap().write(&message);
}

pub fn write_error(board: &Arc<Mutex<Board>>, message: &str) -> () {
    board.lock().unwrap().write_error(&message);
}
