/*
 * Copyright 2026 Edmundo Carmona Antoranz
 * Released under the terms of GPLv3
 *
 * Released as part of cdmp
 */
use crate::player::Player;

pub trait Module {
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
pub struct RootModule {
    player: Player,
}

impl RootModule {
    pub fn new() -> Box<RootModule> {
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
                self.player.play_file(filename.to_string()).unwrap()
            }
            true
        } else if command.starts_with("/stop") {
            self.player.stop().unwrap();
            true
        } else if command == "/quit" {
            self.player.quit().unwrap();
            false // we let it slide so it is caught outside
        } else {
            false
        }
    }

    /**
     * Help for the root module, which (probably?) works for all modules
     */
    fn print_help(&self) {
        println!("exit:             exit the current module");
        println!("/help:            Print this help message");
        println!("/play <filename>: Play a certain music file");
        println!("/stop:            Stop playing music");
        println!("/quit:            exit CDMP");
    }
}
