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

pub fn delete_characters_to_the_right(size: usize) {
    print!("\x1b[{}P", size.to_string())
}

// this might come handy later
pub fn _move_cursor_up(lines: usize) {
    print!("\u{1b}[{}A", lines.to_string())
}

pub fn clear_line_to_the_right() {
    print!("\x1b[K")
}
