/*
 * Copyright 2026 Edmundo Carmona Antoranz
 * Released under the terms of GPLv3
 *
 * Released as part of cdmp
 */
use crate::ui::terminal;
use std::io::{Write, stdout};

/**
 * Board where things will be displayed. (Might end up taking all the screen)
 * The last line of the board is a line about **state**, the preceding lines
 * is where things will be written (at least as of right now)
 */
pub struct Board {
    state: String,
}

impl Board {
    pub fn new() -> Board {
        Board {
            state: "-".to_string(),
        }
    }

    pub fn set_state(&mut self, state: String) {
        print!("{}", terminal::save_cursor_position());
        self.state = state;
        // refresh state
        print!("{}", terminal::move_cursor_up(1));
        print!("{}", self.state);
        print!("{}", terminal::restore_cursor_position());
        stdout().flush().unwrap();
    }

    fn write_raw(&self, message: &str) {
        // go up one line (to state line)
        print!("{}", terminal::move_cursor_up(1));
        print!(
            "{}{}{}\n",
            terminal::goto_start_of_line(),
            message,
            terminal::clear_line_to_the_right()
        );
        print!("{}\n", self.state);
        stdout().flush().unwrap()
    }

    pub fn write(&self, message: &str) -> () {
        self.write_raw(message);
    }

    pub fn write_error(&self, message: &str) -> () {
        self.write_raw(format!("error: {}", message).as_str());
    }
}
