/*
 * Copyright 2026 Edmundo Carmona Antoranz
 * Released under the terms of GPLv3
 *
 * Released as part of cdmp
 */
use crate::ui::board::BoardCommand::{PrintError, PrintLine, Quit, SetState};
use crate::ui::terminal;
use log::debug;
use std::io::{Write, stdout};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, mpsc};
use std::thread;

enum BoardCommand {
    PrintLine(String),
    PrintError(String),
    SetState(String),
    Quit(),
}

/**
 * Board where things will be displayed. (Might end up taking all the screen)
 * The last line of the board is a line about **state**, the preceding lines
 * is where things will be written (at least rigth now)
 */
pub struct Board {
    state: String,
    tx: Sender<BoardCommand>,
}

impl Board {
    pub fn new() -> Arc<Mutex<Board>> {
        let (tx, rx) = mpsc::channel();
        let board = Arc::new(Mutex::new(Board {
            state: "-".to_string(),
            tx,
        }));

        let thread_board = board.clone();
        thread::spawn(move || {
            loop {
                match rx.recv() {
                    Ok(cmd) => match cmd {
                        PrintLine(line) => {
                            thread_board.lock().unwrap().write(line.as_str());
                        }
                        PrintError(err) => {
                            thread_board.lock().unwrap().write_error(err.as_str());
                        }
                        SetState(state) => {
                            thread_board.lock().unwrap().set_state(state);
                        }
                        Quit() => {
                            break;
                        }
                    },
                    Err(e) => {
                        debug!("Channel to read commands has been closed: {}", e);
                        break;
                    }
                }
            }
            debug!("Stopping board loop");
        });

        board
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

    fn write_raw(&mut self, message: &str) {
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

    fn write(&mut self, message: &str) -> () {
        self.write_raw(message);
    }

    fn write_error(&mut self, message: &str) -> () {
        self.write_raw(format!("error: {}", message).as_str());
    }

    fn send_command(&self, command: BoardCommand) -> Result<(), String> {
        match self.tx.send(command) {
            Ok(_) => Ok(()),
            Err(error) => Err(error.to_string()),
        }
    }
}

pub fn write(board: &Arc<Mutex<Board>>, message: &str) {
    board
        .lock()
        .unwrap()
        .send_command(PrintLine(message.to_string()))
        .unwrap()
}

pub fn write_error(board: &Arc<Mutex<Board>>, message: &str) {
    board
        .lock()
        .unwrap()
        .send_command(PrintError(message.to_string()))
        .unwrap()
}

pub fn set_state(board: &Arc<Mutex<Board>>, state: String) {
    board.lock().unwrap().send_command(SetState(state)).unwrap()
}

pub fn quit(board: &Arc<Mutex<Board>>) {
    board.lock().unwrap().send_command(Quit()).unwrap()
}
