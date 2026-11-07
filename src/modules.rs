/*
 * Copyright 2026 Edmundo Carmona Antoranz
 * Released under the terms of GPLv3
 *
 * Released as part of cdmp
 */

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
pub struct RootModule {}

impl RootModule {
    pub fn new() -> Box<RootModule> {
        Box::new(RootModule {})
    }
}

impl Module for RootModule {
    fn get_name(&self) -> &str {
        "/"
    }

    fn exec_command(&mut self, _command: String) -> bool {
        false
    }

    /**
     * Help for the root module, which (probably?) works for all modules
     */
    fn print_help(&self) {
        println!("/exit:             exit the current module");
        println!("/help:            Print this help message");
        println!("/play <filename>: Play a certain music file");
        println!("/stop:            Stop playing music");
        println!("/quit:            exit CDMP");
    }
}
