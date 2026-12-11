/*
 * Copyright (c) 2026 Edmundo Carmona Antoranz
 * Released under the terms of GPLv3
 *
 * Released as part of cdmp
 */
use crate::ui::autocomplete::AutocompleteItem;
use crate::ui::terminal::Terminal;
use log::trace;
use shellwords::escape;
use std::io;
use std::io::{Read, Write, stdout};
use std::sync::{Arc, Mutex};
use text_buffer::Buffer;

pub enum PromptEvent {
    Error(String),
    KeyPressed(String, char), // current content of buffer (after processing), key that was pressed
    NewLine(String),
    Tab(String), // string is the current content of the prompt
    Shortcut(char),
}

pub struct Prompt {
    history: Vec<Buffer>, // current buffer is what is pointed to by history_index
    history_index: usize, // 0 is last item, 1 = one before last, 2 = 2 before last, and so on
    prefix: String,
    shortcuts: Vec<char>,
}

impl Prompt {
    pub fn new(history: Vec<String>) -> Self {
        let mut history_buffer = history
            .iter()
            .map(|s| {
                let mut buffer = Buffer::new();
                buffer.insert(s.as_str());
                buffer
            })
            .collect::<Vec<Buffer>>();
        history_buffer.insert(0, Buffer::new()); // first item is empty for the user to fill
        Prompt {
            history: history_buffer,
            history_index: 0,
            prefix: String::new(),
            shortcuts: vec![],
        }
    }

    pub fn get_history(&self) -> Vec<String> {
        self.history
            .iter()
            .map(|s| s.to_string())
            .collect::<Vec<String>>()
    }

    pub fn set_shortcuts(&mut self, shortcuts: Vec<char>) {
        self.shortcuts = shortcuts;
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

    fn set_history_index(&mut self, new_index: usize, terminal: &Terminal) -> Result<(), String> {
        if new_index >= self.history.len() {
            return Err("Trying to set history index over the history length".to_string());
        }

        // we can still move one item higher into history
        self.history_index = new_index;

        // replace the content of the prompt on stdout
        // go back and write new content
        self.write_prompt(terminal); // this already flushes
        Ok(())
    }

    pub fn next_event(&mut self, terminal: Arc<Mutex<Terminal>>) -> PromptEvent {
        match self.read_char() {
            Err(err) => {
                trace!("Error reading from stdin: {}", err);
                PromptEvent::Error(format!("Error reading from stdin: {}", err))
            }
            Ok(char) => {
                for shortcut in self.shortcuts.clone() {
                    if shortcut == char {
                        return PromptEvent::Shortcut(char);
                    }
                }
                match char {
                    '\u{8}' => {
                        // backspace
                        if self.history[self.history_index].len() > 0 {
                            self.history[self.history_index].delete_backwards(1);
                            print!("{} ", char); // backspace, space
                        }
                    }
                    '\u{9}' => {
                        return PromptEvent::Tab(self.history[self.history_index].to_string());
                    }
                    '\u{a}' => {
                        let orig_command = self.history[self.history_index].to_string();
                        let trimmed_command = orig_command.trim().to_string();
                        if trimmed_command.len() > 0 {
                            if self.history.len() > 1 {
                                // using the last item in history
                                let trimmed_previous =
                                    self.history[1].to_string().trim().to_string();
                                if trimmed_previous != trimmed_command {
                                    if self.history_index > 0 {
                                        // insert a new item in history like the one we are using right now
                                        self.history.insert(0, Buffer::new());
                                        self.history[0].insert(trimmed_command.as_str());
                                    }
                                    self.history.insert(0, Buffer::new());
                                } else {
                                    /*
                                     * reset the buffer of the _last_ line (if working on a line other
                                     * than the last, then the last line is not even processed when hitting ENTER
                                     */
                                    let length = self.history[0].len();
                                    self.history[0].delete_backwards(length);
                                }
                            } else {
                                self.history.insert(0, Buffer::new());
                            }
                        } else {
                            let length = self.history[0].len();
                            self.history[0].delete_backwards(length);
                        }
                        self.set_history_index(0, &terminal.lock().unwrap())
                            .unwrap();
                        return PromptEvent::NewLine(trimmed_command.into());
                    }
                    '\u{2190}' => {
                        // LEFT
                    }
                    '\u{2191}' => {
                        // UP
                        if self.history_index + 1 < self.history.len() {
                            self.set_history_index(
                                self.history_index + 1,
                                &terminal.lock().unwrap(),
                            )
                            .unwrap();
                        }
                    }
                    '\u{2192}' => {
                        // RIGHT
                    }
                    '\u{2193}' => {
                        // DOWN
                        if self.history_index > 0 {
                            self.set_history_index(
                                self.history_index - 1,
                                &terminal.lock().unwrap(),
                            )
                            .unwrap();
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

    pub fn common_root(word1: String, word2: String) -> String {
        let mut i = 0;
        let mut res = vec![];
        let chars1 = word1.chars().collect::<Vec<char>>();
        let chars2 = word2.chars().collect::<Vec<char>>();
        while i < chars1.len() && i < chars2.len() && chars1[i] == chars2[i] {
            res.push(chars1[i]);
            i += 1;
        }
        res.iter().cloned().collect::<String>()
    }

    pub fn set_autocomplete(&mut self, options: Vec<AutocompleteItem>) {
        if options.len() > 0 {
            // is there a common root
            let last_word = shellwords::split(self.history[self.history_index].as_str())
                .unwrap()
                .last()
                .map(|s| s.to_string())
                .unwrap_or("".to_string());
            let mut common_root = options[0].name.clone();
            for option in options[1..].iter() {
                common_root = Prompt::common_root(common_root, option.name.clone());
            }
            if common_root.len() > 0 && common_root.len() > last_word.len() {
                // let's add to the prompt the parts that are common _past_ the last_word
                self.history[self.history_index]
                    .insert(escape(common_root[last_word.len()..].as_str()).as_str());
            }
            if options.len() == 1 {
                let option = &options[0];
                if option.is_directory {
                    self.history[self.history_index].insert_char('/')
                } else {
                    self.history[self.history_index].insert_char(' ');
                }
            }
        }
    }

    /**
     * Need to write the prompt (i.e. the line has been cleaned, but it can happen because of other events)
     *
     * The cursor must already be at the prompt position
     */
    pub fn write_prompt(&self, terminal: &Terminal) {
        print!(
            "{}{}{}{}:{}{}",
            terminal.goto_start_of_line(),
            Terminal::color_green(),
            self.prefix,
            Terminal::reset_all_attributes(),
            self.history[self.history_index],
            terminal.clear_line_to_the_right()
        );
        stdout().flush().unwrap();
    }

    pub fn set_prefix(&mut self, prefix: String, terminal: &Terminal) {
        self.prefix = prefix;
        self.write_prompt(terminal);
    }
}
