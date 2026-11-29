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
    shortcuts: Vec<(String, String)>,
}

impl Board {
    pub fn new() -> Board {
        /*
         * setting up "the board" space, 2 lines before last is "state",
         * line before last is the prompt
         * the last line is the shortcuts. The space before them is where
         * we will show messages.
         */
        print!("{}", "\n".repeat(3));
        Board {
            state: "Stopped".to_string(),
            shortcuts: vec![],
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

    pub fn raw_shortcuts(&self, terminal: &Terminal) -> String {
        let green = terminal.color_green();
        let reset_all_attributes = terminal.reset_all_attributes();
        let mut res = "".to_string();
        for (shortcut, description) in self.shortcuts.clone() {
            res.push_str(
                format!(
                    "{}{}{}:{} ",
                    green, shortcut, reset_all_attributes, description
                )
                .as_str(),
            );
        }
        res
    }

    pub fn set_shortcuts(&mut self, shortcuts: Vec<(String, String)>, terminal: &Terminal) {
        print!("{}", terminal.save_cursor_position());
        // refresh shortcuts
        self.shortcuts = shortcuts;
        print!(
            "{}{}{}{}",
            terminal.move_cursor_down(1),
            terminal.goto_start_of_line(),
            self.raw_shortcuts(terminal),
            terminal.clear_line_to_the_right(),
        );
        print!("{}", terminal.restore_cursor_position());
        stdout().flush().unwrap();
    }

    pub fn write_raw(&self, message: &str, terminal: Arc<Mutex<Terminal>>) {
        let terminal = terminal.lock().unwrap();
        print!(
            "{}{}{}{}\n{}{}\n\n{}{}{}{}{}",
            // go up one line (to state line)
            terminal.move_cursor_up(1),
            terminal.goto_start_of_line(),
            message,
            terminal.clear_line_to_the_right(),
            // there is a new line over here
            self.state,
            terminal.clear_line_to_the_right(),
            // there is a new line over here which is the position of the prompt
            // another new line, which is position of the shortcuts
            self.raw_shortcuts(&terminal),
            terminal.clear_line_to_the_right(),
            // now we go up 1 line to write the prompt
            terminal.move_cursor_up(1),
            terminal.goto_start_of_line(),
            terminal.clear_line_to_the_right(),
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
