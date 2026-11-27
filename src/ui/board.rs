/*
 * Copyright (c) 2026 Edmundo Carmona Antoranz
 * Released under the terms of GPLv3
 *
 * Released as part of cdmp
 */
use crate::ui::terminal::Terminal;
use std::io::{Write, stdout};
use std::sync::{Arc, Mutex};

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
        /*
         * setting up "the board" space, line before last is "state",
         * the last line is the prompt. The space before them is where
         * we will show messages.
         */
        print!("{}", "\n".repeat(2));
        Board {
            state: "Stopped".to_string(),
        }
    }

    pub fn set_state(&mut self, state: String, terminal: &Terminal) {
        print!("{}", terminal.save_cursor_position());
        self.state = state;
        // refresh state
        print!(
            "{}{}{}{}",
            terminal.move_cursor_up(1),
            terminal.goto_start_of_line(),
            self.state,
            terminal.clear_line_to_the_right(),
        );
        print!("{}", terminal.restore_cursor_position());
        stdout().flush().unwrap();
    }

    pub fn write_raw(&self, message: &str, terminal: Arc<Mutex<Terminal>>) {
        let terminal = terminal.lock().unwrap();
        println!(
            "{}{}{}{}\n{}{}",
            // go up one line (to state line)
            terminal.move_cursor_up(1),
            terminal.goto_start_of_line(),
            message,
            terminal.clear_line_to_the_right(),
            // there is a new line over here
            self.state,
            terminal.clear_line_to_the_right()
        );
    }

    pub fn write(&self, message: &str, terminal: Arc<Mutex<Terminal>>) -> () {
        self.write_raw(message, terminal);
    }

    pub fn write_error(&self, message: &str, terminal: Arc<Mutex<Terminal>>) -> () {
        let (red, reset_all_attributes) = {
            let terminal = terminal.lock().unwrap();
            (terminal.color_red(), terminal.reset_all_attributes())
        };
        self.write_raw(
            format!("{}{}{}", red, message, reset_all_attributes).as_str(),
            terminal,
        );
    }
}
