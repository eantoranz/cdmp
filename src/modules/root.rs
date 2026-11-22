/*
 * Copyright 2026 Edmundo Carmona Antoranz
 * Released under the terms of GPLv3
 *
 * Released as part of cdmp
 */

use crate::CdmpCommand;
use crate::CdmpCommand::{
    AddFile, ExitModule, NextTrack, Pause, Play, PreviousTrack, PrintHelp, Quit, Stop,
};
use crate::modules::{Module, ModuleCommand};

struct AddFileCommand {}

struct NextTrackCommand {}

struct PlayCommand {}

struct PauseCommand {}

struct PreviousTrackCommand {}

struct StopCommand {}

struct QuitCommand {}

struct HelpCommand {}

struct ExitCommand {}

impl ModuleCommand for AddFileCommand {
    fn get_keyword(&self) -> &str {
        "/add"
    }

    fn process_params(&self, params: Vec<String>) -> Result<CdmpCommand, String> {
        if params.len() < 1 {
            Err("You need to provide the filename to add".into())
        } else {
            Ok(AddFile(params[0].to_string()))
        }
    }

    fn get_help(&self) -> (&str, &str) {
        ("<filename>", "Add a certain music file to playlist")
    }
}

impl ModuleCommand for PlayCommand {
    fn get_keyword(&self) -> &str {
        "/play"
    }

    fn process_params(&self, _params: Vec<String>) -> Result<CdmpCommand, String> {
        Ok(Play())
    }

    fn get_help(&self) -> (&str, &str) {
        ("", "Start playing")
    }
}

impl ModuleCommand for PauseCommand {
    fn get_keyword(&self) -> &str {
        "/pause"
    }

    fn process_params(&self, _params: Vec<String>) -> Result<CdmpCommand, String> {
        Ok(Pause())
    }

    fn get_help(&self) -> (&str, &str) {
        ("", "Pause playing")
    }
}

impl ModuleCommand for NextTrackCommand {
    fn get_keyword(&self) -> &str {
        "/next"
    }

    fn process_params(&self, _params: Vec<String>) -> Result<CdmpCommand, String> {
        Ok(NextTrack())
    }

    fn get_help(&self) -> (&str, &str) {
        ("", "Play next track from the playlist")
    }
}

impl ModuleCommand for PreviousTrackCommand {
    fn get_keyword(&self) -> &str {
        "/prev"
    }

    fn process_params(&self, _params: Vec<String>) -> Result<CdmpCommand, String> {
        Ok(PreviousTrack())
    }

    fn get_help(&self) -> (&str, &str) {
        ("", "Play previous track from the playlist")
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
            Box::new(AddFileCommand {}),
            Box::new(NextTrackCommand {}),
            Box::new(PlayCommand {}),
            Box::new(PauseCommand {}),
            Box::new(PreviousTrackCommand {}),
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
