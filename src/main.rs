/*
 * Copyright 2026 Edmundo Carmona Antoranz
 * Released under the terms of GPLv3
 *
 * Released as part of cdmp
 */

use env_logger::Env;

mod args;
mod modules;
mod player;
mod ui;

use crate::args::Args;
use crate::modules::{Module, RootModule};
use crate::player::Player;
use crate::ui::board::Board;
use clap::Parser;
use log::{debug, info};
use ui::prompt::{Prompt, PromptEvent};

/**
 * When the app starts, it only has the Root module
 */
struct CDMP {
    args: Args,
    current_modules: Vec<Box<dyn Module>>,
    board: Board,
    prompt: Prompt,
    player: Player,
}

impl CDMP {
    fn new() -> CDMP {
        let args = Args::parse();
        let current_modules: Vec<Box<dyn Module>> = vec![RootModule::new()];
        let board = Board::new();
        let prompt = Prompt::new();
        let player = Player::new();
        CDMP {
            args,
            current_modules,
            board,
            prompt,
            player,
        }
    }

    fn run(&mut self) {
        self.board.write("Welcome to CDMP!");
        self.board.write("send '/help' if you need some help");
        info!("Running CDMP");
        self.exec_modules()
    }

    fn write_prompt(&mut self) {
        let mut prefix = "".to_string();
        prefix = self.current_modules[0].get_name().to_string();
        for module in self.current_modules[1..].iter() {
            prefix += format!("->{}", module.get_name()).as_str();
        }
        prefix += ":";
        self.prompt.write_prompt(prefix.as_str());
    }

    /**
     * Run the current modules
     */
    fn exec_modules(&mut self) {
        self.args
            .file
            .as_ref()
            .map(|file| self.play_file(format!("{}", file.display())));
        while !self.current_modules.is_empty() {
            // print the prompt
            self.write_prompt();

            let prompt_event = self.prompt.next_event();
            match prompt_event {
                PromptEvent::Error(err) => {
                    self.board
                        .write_error(format!("Error reading from prompt: {}", err).as_str());
                }
                PromptEvent::KeyPressed(_s, _c) => self.prompt.write_prompt(""),
                PromptEvent::NewLine(command) => {
                    self.board.write("<INTRO>"); // CR
                    debug!("Command from prompt: {}", command);
                    let mut command_handled = false;
                    for module in self.current_modules.iter_mut().rev() {
                        command_handled = module.exec_command(command.clone());
                        if command_handled {
                            continue;
                        }
                    }
                    if !command_handled {
                        if command.starts_with("/play") {
                            if command == "/play" {
                                self.board
                                    .write_error("You need to provide the filename to play");
                            } else {
                                // the user wants to play a certain file
                                let filename = command.splitn(2, ' ').nth(1).unwrap();
                                self.play_file(filename.to_string());
                            }
                            continue;
                        } else if command.starts_with("/stop") {
                            self.player.stop().unwrap();
                            continue;
                        } else if command == "/quit" {
                            self.player.quit().unwrap();
                            break;
                        } else if command == "/help" {
                            // we print the help of all the modules that are loaded at the moment
                            for module in self.current_modules.iter() {
                                self.board
                                    .write(format!("Module {} help: ", module.get_name()).as_str());
                                module.print_help();
                                self.board.write("");
                            }
                            self.print_help();
                        } else if command == "/quit" {
                            break;
                        } else if command == "/exit" {
                            // pop one module
                            self.current_modules.pop();
                            continue;
                        } else {
                            self.board
                                .write_error(format!("Unknown command: {}", command).as_str());
                            self.board.write_error("Consider running '/help'");
                        }
                    }
                    self.board.write("");
                }
            }
        }
    }

    fn play_file(&self, filename: String) {
        self.player.play_file(filename).unwrap()
    }

    fn print_help(&self) {
        self.board
            .write("/exit:            exit the current module");
        self.board
            .write("/help:            Print this help message");
        self.board
            .write("/play <filename>: Play a certain music file");
        self.board.write("/stop:            Stop playing music");
        self.board.write("/quit:            exit CDMP");
    }
}

/**
 * Read input from user until a command is specified
 */
fn main() {
    env_logger::Builder::from_env(Env::default()).init();
    let mut cdmp = CDMP::new();
    cdmp.run();
    // if we are over here, we are done
    println!();
    println!("Thanks for using cdmp");
}
