/*
 * Copyright 2026 Edmundo Carmona Antoranz
 * Released under the terms of GPLv3
 *
 * Released as part of cdmp
 */
use std::io;
use std::os::fd::AsRawFd;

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

pub fn delete_characters_to_the_right(characters: usize) -> String {
    format!("\x1b[{}P", characters)
}

// this might come handy later
pub fn move_cursor_up(lines: usize) -> String {
    format!("\x1b[{}A", lines)
}

pub fn clear_line_to_the_right() -> String {
    "\x1b[0K".into()
}

pub fn goto_start_of_line() -> String {
    "\r".into()
}

pub fn save_cursor_position() -> String {
    "\x1b7".into()
}

pub fn restore_cursor_position() -> String {
    "\x1b8".into()
}
