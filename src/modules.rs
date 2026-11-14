/*
 * Copyright 2026 Edmundo Carmona Antoranz
 * Released under the terms of GPLv3
 *
 * Released as part of cdmp
 */
use std::collections::HashMap;

pub trait Module {
    fn get_name(&self) -> &str;

    /**
     * Exec a given command. It returns whether the command was processed by this module
     */
    fn exec_command(&mut self, command: String) -> bool;

    fn get_help(&self) -> HashMap<&str, &str>;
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
    fn get_help(&self) -> HashMap<&str, &str> {
        HashMap::from([
            ("/exit", "Exit the current module"),
            ("/help", "Print this help message"),
            ("/play <filename>", "Play a certain music file"),
            ("/stop", "Stop playing music"),
            ("/quit", "Quit CDMP"),
        ])
    }
}
