/*
 * Copyright 2026 Edmundo Carmona Antoranz
 * Released under the terms of GPLv3
 *
 * Released as part of cdmp
 */

use crate::CdmpCommand;
use crate::CdmpCommand::{ExitModule, PlayFile, PrintHelp, Quit, Stop};
use crate::modules::{Module, ModuleCommand};

struct PlayFileCommand {}
struct StopCommand {}

struct QuitCommand {}

struct HelpCommand {}

struct ExitCommand {}

impl ModuleCommand for PlayFileCommand {
    fn get_keyword(&self) -> &str {
        "/play"
    }

    fn process_params(&self, params: Vec<String>) -> Result<CdmpCommand, String> {
        if params.len() < 1 {
            Err("You need to provide the filename to play".into())
        } else {
            Ok(PlayFile(params[0].to_string()))
        }
    }

    fn get_help(&self) -> (&str, &str) {
        ("<filename>", "Play a certain music file")
    }
}

impl ModuleCommand for StopCommand {
    fn get_keyword(&self) -> &str {
        "/stop"
    }

    fn process_params(&self, _params: Vec<String>) -> Result<CdmpCommand, String> {
        Ok(Stop())
    }

    fn get_help(&self) -> (&str, &str) {
        ("", "Stop playing music")
    }
}

impl ModuleCommand for QuitCommand {
    fn get_keyword(&self) -> &str {
        "/quit"
    }

    fn process_params(&self, _params: Vec<String>) -> Result<CdmpCommand, String> {
        Ok(Quit())
    }

    fn get_help(&self) -> (&str, &str) {
        ("", "Quit CDMP")
    }
}

impl ModuleCommand for HelpCommand {
    fn get_keyword(&self) -> &str {
        "/help"
    }

    fn process_params(&self, _params: Vec<String>) -> Result<CdmpCommand, String> {
        Ok(PrintHelp())
    }

    fn get_help(&self) -> (&str, &str) {
        ("", "Print this help message")
    }
}

impl ModuleCommand for ExitCommand {
    fn get_keyword(&self) -> &str {
        "/exit"
    }

    fn process_params(&self, _params: Vec<String>) -> Result<CdmpCommand, String> {
        Ok(ExitModule())
    }

    fn get_help(&self) -> (&str, &str) {
        ("", "Exit current module")
    }
}

/**
 * Root module for CDMP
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

    fn get_commands(&self) -> Vec<Box<dyn ModuleCommand>> {
        vec![
            Box::new(PlayFileCommand {}),
            Box::new(StopCommand {}),
            Box::new(QuitCommand {}),
            Box::new(HelpCommand {}),
            Box::new(ExitCommand {}),
        ]
    }

    /**
     * Description for the root module
     */
    fn get_description(&self) -> &str {
        "Root module"
    }
}
