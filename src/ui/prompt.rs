/*
 * Copyright 2026 Edmundo Carmona Antoranz
 * Released under the terms of GPLv3
 *
 * Released as part of cdmp
 */
use crate::ui::terminal;
use log::trace;
use std::io;
use std::io::{Read, Write, stdout};
use text_buffer::Buffer;

pub enum PromptEvent {
    Error(String),
    KeyPressed(String, char), // current content of buffer (after processing), key that was pressed
    NewLine(String),
}

pub struct Prompt {
    history: Vec<Buffer>, // current buffer is what is pointed to by history_index
    history_index: usize, // 0 is last item, 1 = one before last, 2 = 2 before last, and so on
    prefix: String,
}

impl Prompt {
    pub fn new() -> Self {
        terminal::setup();
        Prompt {
            history: vec![Buffer::new()],
            history_index: 0,
            prefix: String::new(),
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
        trace!("Read char: {} ({})", first_char, first_char as char);
        let length = if first_char & 0x80 == 0 && first_char != 27 {
            1
        } else if first_char & 0xe0 == 0xc0 {
            2
        } else if first_char & 0xf0 == 0xe0 || first_char == 27 {
            3
        } else if first_char & 0xf8 == 0xf0 {
            4
        } else {
            return Err("Invalid format reading character from stdin".to_string());
        };

        if length == 1 {
            // deal with some special cases
            if first_char == 127 {
                return Ok(8u8 as char); // backspace
            }
        }

        trace!("Length of character to read from stdin: {}", length);
        if length > 1 {
            stdin.read_exact(&mut buffer[1..length]).unwrap();
        }
        let slice = &buffer[..length];
        let final_char = if first_char == 27 {
            // special characters that have to be mapped by hand, apparently as std::from_utf8 seems not to treat them the right way
            if buffer[1] == '[' as u8 {
                match buffer[2] as char {
                    'A' => '\u{2191}', // UP
                    'B' => '\u{2193}', // DOWN
                    'C' => '\u{2192}', // RIGHT
                    'D' => '\u{2190}', // LEFT
                    _ => return Err("Invalid format reading character from stdin".to_string()),
                }
            } else {
                return Err("Invalid format reading character from stdin".to_string());
            }
        } else {
            str::from_utf8(slice).unwrap().chars().next().unwrap()
        };
        trace!(
            "Character read from stdin: {} ({})",
            final_char as u32, final_char
        );
        Ok(final_char)
    }

    fn set_history_index(&mut self, new_index: usize) -> Result<(), String> {
        if new_index >= self.history.len() {
            return Err("Trying to set history index over the history length".to_string());
        }

        let previous_length = self.history[self.history_index].as_str().chars().count();
        let new_length = self.history[new_index].as_str().chars().count();

        // we can still move one item higher into history
        self.history_index = new_index;

        // replace the content of the prompt on stdout
        // go back and write new content
        self.write_prompt(); // this already flushes
        if new_length < previous_length {
            // old buffer was longer than the new one
            print!(
                "{}",
                terminal::delete_characters_to_the_right(previous_length - new_length)
            );
            stdout().flush().unwrap();
        }
        Ok(())
    }

    pub fn next_event(&mut self) -> PromptEvent {
        match self.read_char() {
            Err(err) => {
                trace!("Error reading from stdin: {}", err);
                PromptEvent::Error(format!("Error reading from stdin: {}", err))
            }
            Ok(char) => {
                match char {
                    '\u{8}' => {
                        // backspace
                        if self.history[self.history_index].len() > 0 {
                            self.history[self.history_index].delete_backwards(1);
                            print!("{} ", char); // backspace, space
                        }
                    }
                    '\u{9}' => {
                        // TAB
                    }
                    '\u{a}' => {
                        // enter
                        let res = self.history[self.history_index].to_string();
                        self.history.insert(0, Buffer::new());

                        self.set_history_index(0).unwrap();
                        return PromptEvent::NewLine(res);
                    }
                    '\u{2190}' => {
                        // LEFT
                    }
                    '\u{2191}' => {
                        // UP
                        if self.history_index + 1 < self.history.len() {
                            self.set_history_index(self.history_index + 1).unwrap();
                        }
                    }
                    '\u{2192}' => {
                        // RIGHT
                    }
                    '\u{2193}' => {
                        // DOWN
                        if self.history_index > 0 {
                            self.set_history_index(self.history_index - 1).unwrap();
                        }
                    }
                    // Other special characters? home/end
                    _ => {
                        self.history[self.history_index].insert_char(char);
                    }
                };
                PromptEvent::KeyPressed(self.history[self.history_index].to_string(), char)
            }
        }
    }

    /**
     * Need to write the prompt (the line has been cleaned)
     */
    pub fn write_prompt(&self) {
        print!("\r{}:{}", self.prefix, self.history[self.history_index]);
        print!("{}", terminal::clear_line_to_the_right());
        stdout().flush().unwrap();
    }

    fn get_current_item_content(&self) -> String {
        self.history[self.history_index].to_string()
    }

    /**
     * Delete so many characters to the right of the cursor
     */
    pub fn set_prefix(&mut self, prefix: String) {
        let prev_prefix_length = self.prefix.len();
        let new_prefix_length = prefix.len();
        print!("\r{}:{}", self.prefix, self.get_current_item_content());
        if new_prefix_length < prev_prefix_length {
            // clear so many characters to the right of the cursor
            print!(
                "{}",
                terminal::delete_characters_to_the_right(prev_prefix_length - new_prefix_length)
            );
        }
        self.prefix = prefix;
        stdout().flush().unwrap();
    }
}

impl Drop for Prompt {
    fn drop(&mut self) {
        terminal::unset()
    }
}
