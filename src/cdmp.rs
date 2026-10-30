/*
 * Copyright 2026 Edmundo Carmona Antoranz
 * Released under the terms of GPLv3
 *
 * Released as part of cdmp
 */
mod modules;
mod player;

use crate::cdmp::modules::{Module, RootModule};
use std::io;
use std::io::Write;

/**
 * When the app starts, it only has the Root module
 */
struct CDMP {
    current_modules: Vec<Box<dyn Module>>,
}

impl CDMP {
    fn new() -> CDMP {
        let current_modules: Vec<Box<dyn Module>> = vec![RootModule::new()];
        CDMP { current_modules }
    }

    fn run(&mut self) {
        self.exec_modules()
    }

    /**
     * Read input from user until a command is specified
     */
    fn read_command(&self) -> String {
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        input.trim_end().to_string()
    }

    /**
     * Run the current modules
     */
    fn exec_modules(&mut self) {
        loop {
            // print the prompt
            print!("{}", self.current_modules[0].get_name());
            for module in self.current_modules[1..].iter() {
                print!("->{}", module.get_name());
            }
            print!(":");
            io::stdout().flush().unwrap();

            let command = self.read_command();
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

/**
 * Read input from user until a command is specified
 */
pub fn run_cdmp() {
    println!("Welcome to CDMP!");
    println!("send '/help' if you need some help");
    let mut cdmp = CDMP::new();
    cdmp.run();
    // if we are over here, we are done
    println!();
    println!("Thanks for using cdmp");
}
