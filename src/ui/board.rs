/*
 * Copyright 2026 Edmundo Carmona Antoranz
 * Released under the terms of GPLv3
 *
 * Released as part of cdmp
 */

pub struct Board {}

impl Board {
    pub fn new() -> Board {
        Board {}
    }

    pub fn write(&self, message: &str) -> () {
        println!("{}", message); // write to stdout for the time being
    }

    pub fn write_error(&self, message: &str) -> () {
        eprintln!("{}", message);
    }
}
