/*
 * Copyright 2026 Edmundo Carmona Antoranz
 * Released under the terms of GPLv3
 *
 * Released as part of cdmp
 */
mod player;

use crate::cdmp::player::Player;
use std::io;
use std::io::Write;

/**
 * When the app starts, it only has the Root module
 */
trait Module {
    fn get_name(&self) -> &str;

    /**
     * Exec a given command. It returns whether the command was processed by this module
     */
    fn exec_command(&mut self, command: String) -> bool;

    fn print_help(&self);
}

/**
 * Root module for the CDMP
 */
struct RootModule {
    player: Player,
}

impl RootModule {
    fn new() -> Box<RootModule> {
        Box::new(RootModule {
            player: Player::new(),
        })
    }
}

impl Module for RootModule {
    fn get_name(&self) -> &str {
        "/"
    }

    fn exec_command(&mut self, command: String) -> bool {
        if command.starts_with("/play") {
            if command == "/play" {
                println!("You need to provide the filename to play");
            } else {
                // the user wants to play a certain file
                let filename = command.splitn(2, ' ').nth(1).unwrap();
                self.player.play_music_file(filename.to_string()).unwrap()
            }
            true
        } else {
            false
        }
    }

    /**
     * Help for the root module, which (probably?) works for all modules
     */
    fn print_help(&self) {
        println!("exit: exit the current module");
        println!("/help: Print this help message");
        println!("/play <filename>: Play a certain music file");
        println!("/quit: exit CDMP");
    }
}

/**
 * Read input from user until a command is specified
 */
fn read_command() -> String {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    input.trim_end().to_string()
}

/**
 * Run the current modules
 */
fn exec_modules(current_modules: &mut Vec<Box<dyn Module>>) {
    loop {
        // print the prompt
        print!("{}", current_modules[0].get_name());
        for module in current_modules[1..].iter() {
            print!("->{}", module.get_name());
        }
        print!(":");
        io::stdout().flush().unwrap();

        let command = read_command();
        let mut command_handled = false;
        for module in current_modules.iter_mut().rev() {
            command_handled = module.exec_command(command.clone());
            if command_handled {
                break;
            }
        }
        if !command_handled {
            // last resort
            if command == "/help" {
                // we print the help of all the modules that are loaded at the moment
                for module in current_modules.iter() {
                    println!("Module {} help: ", module.get_name());
                    module.print_help();
                    println!();
                }
            } else if command == "/quit" {
                break;
            } else if command == "exit" {
                // pop one module
                current_modules.pop();
                if current_modules.is_empty() {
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

pub fn run_cdmp() {
    println!("Welcome to CDMP!");
    println!("send '/help' if you need some help");
    let mut current_modules: Vec<Box<dyn Module>> = vec![RootModule::new()];
    exec_modules(&mut current_modules);
    // if we are over here, we are done
    println!();
    println!("Thanks for using cdmp");
}
