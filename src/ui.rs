/*
 * Copyright (c) 2026 Edmundo Carmona Antoranz
 * Released under the terms of GPLv3
 *
 * Released as part of cdmp
 */
use crate::ui::board::Board;
use crate::ui::prompt::Prompt;
use crate::ui::terminal::Terminal;
use std::sync::{Arc, Mutex};

pub mod autocomplete;
pub mod board;
pub mod prompt;
pub mod terminal;

pub struct UI {
    prompt: Arc<Mutex<Prompt>>,
    board: Arc<Mutex<Board>>,
    terminal: Arc<Mutex<Terminal>>,
}

impl UI {
    pub fn new(history: Vec<String>) -> Self {
        terminal::setup();
        let board = Arc::new(Mutex::new(Board::new())); // at this point we have not created the terminal yet
        let terminal = Terminal::new();
        let prompt = Arc::new(Mutex::new(Prompt::new(history)));
        // when setting up the UI, the UI is ready to start serving.... which means that the last
        // line is also setup so the user can see the shortcuts
        {
            let locked_terminal = terminal.lock().unwrap();
            // set the cursor one line above the last for the user to start writing
            print!(
                "{}{}{}",
                locked_terminal.move_cursor_up(1),
                locked_terminal.goto_start_of_line(),
                locked_terminal.clear_line_to_the_right()
            );
        }
        UI {
            prompt,
            board,
            terminal,
        }
    }

    pub fn prompt(&self) -> Arc<Mutex<Prompt>> {
        self.prompt.clone()
    }

    pub fn board(&self) -> Arc<Mutex<Board>> {
        self.board.clone()
    }

    pub fn terminal(&self) -> Arc<Mutex<Terminal>> {
        self.terminal.clone()
    }

    pub fn set_shortcuts(&self, shortcuts: Vec<(char, String, String)>) {
        let terminal = self.terminal.lock().unwrap();
        self.board.lock().unwrap().set_shortcuts(
            shortcuts
                .iter()
                .map(|it| (it.1.clone(), it.2.clone()))
                .collect(),
            &terminal,
        );
        self.prompt
            .lock()
            .unwrap()
            .set_shortcuts(shortcuts.iter().map(|it| it.0).collect());
    }
}

impl Drop for UI {
    fn drop(&mut self) {
        terminal::unset()
    }
}
