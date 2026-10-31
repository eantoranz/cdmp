/*
 * Copyright 2026 Edmundo Carmona Antoranz
 * Released under the terms of GPLv3
 *
 * Released as part of cdmp
 */
use log::trace;
use std::io;
use std::io::{Read, Write};
use text_buffer::Buffer;

pub struct Prompt {
    buffer: Buffer,
}

impl Prompt {
    pub fn new() -> Self {
        Prompt {
            buffer: Buffer::new(),
        }
    }

    fn read_char(&mut self) -> Result<char, String> {
        let mut stdin = io::stdin();
        let mut buffer = [0u8; 4];
        let first_char: u8;
        match stdin.read_exact(&mut buffer[..1]) {
            Err(error) => return Err(error.to_string()),
            _ => {
                first_char = buffer[0];
            }
        }
        // it's longer
        let length = if first_char & 0x80 == 0 {
            1
        } else if first_char & 0xe0 == 0xc0 {
            2
        } else if first_char & 0xf0 == 0xe0 {
            3
        } else if first_char & 0xf8 == 0xf0 {
            4
        } else {
            return Err("Invalid format reading character from stdin".to_string());
        };

        if length > 1 {
            stdin.read_exact(&mut buffer[1..length]).unwrap();
        }
        let slice = &buffer[..length];
        let final_char = str::from_utf8(slice).unwrap().chars().next().unwrap();
        trace!(
            "Character read from stdin: {} ({})",
            final_char, final_char as u32
        );
        Ok(final_char)
    }

    pub fn get_line(&mut self) -> String {
        let mut stdout = std::io::stdout();
        loop {
            match self.read_char() {
                Err(err) => {
                    eprintln!("Error reading from stdin: {}", err)
                }
                Ok(char) => {
                    match char {
                        '\u{8}' => {
                            // backspace
                            if self.buffer.len() > 0 {
                                self.buffer.delete_backwards(1);
                                stdout.write([char as u8].as_ref()).unwrap();
                            } else {
                                // can't go back another character so do nothing
                            }
                        }
                        '\u{a}' => {
                            // enter
                            let res = self.buffer.to_string();
                            self.buffer.delete_backwards(self.buffer.len());
                            return res;
                        }
                        '\u{2190}' => {
                            // RIGHT
                        }
                        '\u{2191}' => {
                            // UP
                        }
                        '\u{2192}' => {
                            // LEFT
                        }
                        '\u{2193}' => {
                            // DOWN
                        }
                        // Other characters? home/end
                        _ => {
                            self.buffer.insert_char(char);
                            stdout.write([char as u8].as_ref()).unwrap();
                        }
                    }
                }
            }
        }
    }
}
