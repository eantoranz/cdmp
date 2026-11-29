/*
 * Copyright (c) 2026 Edmundo Carmona Antoranz
 * Released under the terms of GPLv3
 *
 * Released as part of cdmp
 */
use std::io;
use std::os::fd::AsRawFd;
use std::sync::{Arc, Mutex};

pub fn setup() {
    //disable echoing
    let fd = io::stdin().as_raw_fd();
    let mut termios = termios::Termios::from_fd(fd).unwrap();
    termios.c_lflag &= !(termios::ECHO | termios::ICANON);
    termios::tcsetattr(fd, termios::TCSANOW, &termios).unwrap();
}

pub fn unset() {
    let fd = io::stdin().as_raw_fd();
    let mut termios = termios::Termios::from_fd(fd).unwrap();
    termios.c_lflag |= termios::ECHO | termios::ICANON;
    termios::tcsetattr(fd, termios::TCSANOW, &termios).unwrap();
}

pub struct Terminal {}

impl Terminal {
    pub fn new() -> Arc<Mutex<Self>> {
        Arc::new(Mutex::new(Terminal {}))
    }

    pub fn color_green(&self) -> String {
        // bold green
        "\x1b[1;92m".into()
    }

    pub fn color_red(&self) -> String {
        // bold red
        "\x1b[1;91m".into()
    }

    pub fn reset_all_attributes(&self) -> String {
        "\x1b[0m".into()
    }

    pub fn move_cursor_up(&self, lines: usize) -> String {
        format!("\x1b[{}A", lines)
    }

    pub fn move_cursor_down(&self, lines: usize) -> String {
        format!("\x1b[{}B", lines)
    }

    pub fn clear_line_to_the_right(&self) -> String {
        "\x1b[0K".to_string()
    }

    pub fn goto_start_of_line(&self) -> String {
        "\r".into()
    }

    pub fn save_cursor_position(&self) -> String {
        "\x1b7".to_string()
    }

    pub fn restore_cursor_position(&self) -> String {
        "\x1b8".to_string()
    }
}
