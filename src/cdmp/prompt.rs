/*
 * Copyright 2026 Edmundo Carmona Antoranz
 * Released under the terms of GPLv3
 *
 * Released as part of cdmp
 */
use std::io;

pub struct Prompt {}

impl Prompt {
    pub fn new() -> Self {
        Prompt {}
    }

    pub fn get_line(&self) -> String {
        // get next line from prompt
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        input.trim_end().to_string()
    }
}
