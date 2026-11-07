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
use clap::Parser;
use log::{debug, info};
use std::io;
use std::io::Write;
use ui::prompt::{Prompt, PromptEvent};

/**
 * When the app starts, it only has the Root module
 */
struct CDMP {
    args: Args,
    current_modules: Vec<Box<dyn Module>>,
    prompt: Prompt,
    player: Player,
}

impl CDMP {
    fn new() -> CDMP {
        let args = Args::parse();
        let current_modules: Vec<Box<dyn Module>> = vec![RootModule::new()];
        let prompt = Prompt::new();
        let player = Player::new();
        CDMP {
            args,
            current_modules,
            prompt,
            player,
        }
    }

    fn run(&mut self) {
        println!("Welcome to CDMP!");
        println!("send '/help' if you need some help");
        info!("Running CDMP");
        self.exec_modules()
    }

    /**
     * Run the current modules
     */
    fn exec_modules(&mut self) {
        self.args
            .file
            .as_ref()
            .map(|file| self.play_file(format!("{}", file.display())));
        let mut print_header = true;
        while !self.current_modules.is_empty() {
            // print the prompt
            if print_header {
                print!("{}", self.current_modules[0].get_name());
                for module in self.current_modules[1..].iter() {
                    print!("->{}", module.get_name());
                }
                print!(":");
                io::stdout().flush().unwrap();
                print_header = false;
            }

            let prompt_event = self.prompt.next_event();
            match prompt_event {
                PromptEvent::Error(err) => {
                    println!("Error reading from prompt: {}", err);
                }
                PromptEvent::KeyPressed(_s, _c) => {}
                PromptEvent::NewLine(command) => {
                    print_header = true;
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
                                println!("You need to provide the filename to play");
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
                                println!("Module {} help: ", module.get_name());
                                module.print_help();
                                println!();
                            }
                            print_help();
                        } else if command == "/quit" {
                            break;
                        } else if command == "/exit" {
                            // pop one module
                            self.current_modules.pop();
                            continue;
                        } else {
                            println!("Unknown command: {}", command);
                            println!("Consider running '/help'");
                        }
                    }
                    println!();
                }
            }
        }
    }

    fn play_file(&self, filename: String) {
        self.player.play_file(filename).unwrap()
    }
}

fn print_help() {
    println!("/exit:            exit the current module");
    println!("/help:            Print this help message");
    println!("/play <filename>: Play a certain music file");
    println!("/stop:            Stop playing music");
    println!("/quit:            exit CDMP");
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
