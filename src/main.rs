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
mod prompt;

use crate::args::Args;
use crate::modules::{Module, RootModule};
use crate::prompt::{Prompt, PromptEvent};
use clap::Parser;
use log::{debug, info};
use std::io;
use std::io::Write;

/**
 * When the app starts, it only has the Root module
 */
struct CDMP {
    args: Args,
    current_modules: Vec<Box<dyn Module>>,
    prompt: Prompt,
}

impl CDMP {
    fn new() -> CDMP {
        let args = Args::parse();
        let current_modules: Vec<Box<dyn Module>> = vec![RootModule::new()];
        let prompt = Prompt::new();
        CDMP {
            args,
            current_modules,
            prompt,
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
            .map(|file| self.current_modules[0].exec_command(format!("/play {}", file.display())));
        let mut print_header = true;
        loop {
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
                            break;
                        }
                    }
                    if !command_handled {
                        // last resort
                        if command == "/help" {
                            // we print the help of all the modules that are loaded at the moment
                            for module in self.current_modules.iter() {
                                println!("Module {} help: ", module.get_name());
                                module.print_help();
                                println!();
                            }
                        } else if command == "/quit" {
                            break;
                        } else if command == "exit" {
                            // pop one module
                            self.current_modules.pop();
                            if self.current_modules.is_empty() {
                                break;
                            }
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
