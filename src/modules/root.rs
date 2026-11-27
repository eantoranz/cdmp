/*
 * Copyright (c) 2026 Edmundo Carmona Antoranz
 * Released under the terms of GPLv3
 *
 * Released as part of cdmp
 */
use crate::CDMP;
use crate::modules::playlist::Playlist;
use crate::modules::{Module, ModuleCommand};
use crate::player::CdmpTrack;
use clap::Parser;
use std::path::PathBuf;
use std::rc::Rc;
use std::slice::Iter;

struct AddFileCommand {}

struct NextTrackCommand {}

struct PlayCommand {}

struct PauseCommand {}

struct PreviousTrackCommand {}

struct StopCommand {}

struct QuitCommand {}

struct HelpCommand {}

struct ExitCommand {}

#[derive(Parser, Debug)]
#[command(no_binary_name = true)]
struct CommandArgs {
    #[arg(required = false, help = "Files to add")]
    pub files: Vec<PathBuf>,
}

impl ModuleCommand for AddFileCommand {
    fn get_keyword(&self) -> &str {
        "add"
    }

    fn process_params(&self, cdmp: &mut CDMP, params: Iter<String>) -> Result<(), String> {
        let parsed_params = CommandArgs::try_parse_from(params).or_else(|e| Err(e.to_string()))?;

        let mut tracks = vec![];
        for file in parsed_params.files.iter() {
            let filename = file.display().to_string();
            match CdmpTrack::new(filename.clone()) {
                Ok(track) => {
                    tracks.push(track);
                }
                Err(err) => cdmp.write_error_on_board(
                    format!(
                        "Error loading track from filename {}: {}",
                        filename,
                        err.as_str()
                    )
                    .as_str(),
                ),
            }
        }
        for track in tracks {
            let filename = track.get_filename();
            let mut player = cdmp.player.lock().unwrap();
            player.add_to_playlist(track);
            cdmp.write_on_board(format!("Successfully added track from {}", filename).as_str())
        }
        Ok(())
    }

    fn get_help(&self) -> (&str, &str) {
        ("filename...", "Add tracks to the playlist")
    }
}

impl ModuleCommand for PlayCommand {
    fn get_keyword(&self) -> &str {
        "play"
    }

    fn process_params(&self, cdmp: &mut CDMP, _params: Iter<String>) -> Result<(), String> {
        cdmp.player.lock().unwrap().play()
    }

    fn get_help(&self) -> (&str, &str) {
        ("", "Start playing")
    }
}

impl ModuleCommand for PauseCommand {
    fn get_keyword(&self) -> &str {
        "pause"
    }

    fn process_params(&self, cdmp: &mut CDMP, _params: Iter<String>) -> Result<(), String> {
        Ok(cdmp.player.lock().unwrap().pause())
    }

    fn get_help(&self) -> (&str, &str) {
        ("", "Pause playing")
    }
}

impl ModuleCommand for NextTrackCommand {
    fn get_keyword(&self) -> &str {
        "next"
    }

    fn process_params(&self, cdmp: &mut CDMP, _params: Iter<String>) -> Result<(), String> {
        cdmp.player.lock().unwrap().next()
    }

    fn get_help(&self) -> (&str, &str) {
        ("", "Play next track from the playlist")
    }
}

impl ModuleCommand for PreviousTrackCommand {
    fn get_keyword(&self) -> &str {
        "prev"
    }

    fn process_params(&self, cdmp: &mut CDMP, _params: Iter<String>) -> Result<(), String> {
        cdmp.player.lock().unwrap().prev()
    }

    fn get_help(&self) -> (&str, &str) {
        ("", "Play previous track from the playlist")
    }
}

impl ModuleCommand for StopCommand {
    fn get_keyword(&self) -> &str {
        "stop"
    }

    fn process_params(&self, cdmp: &mut CDMP, _params: Iter<String>) -> Result<(), String> {
        Ok(cdmp.player.lock().unwrap().stop())
    }

    fn get_help(&self) -> (&str, &str) {
        ("", "Stop playing music")
    }
}

impl ModuleCommand for QuitCommand {
    fn get_keyword(&self) -> &str {
        "quit"
    }

    fn process_params(&self, cdmp: &mut CDMP, _params: Iter<String>) -> Result<(), String> {
        Ok(cdmp.quit())
    }

    fn get_help(&self) -> (&str, &str) {
        ("", "Quit CDMP")
    }
}

impl ModuleCommand for HelpCommand {
    fn get_keyword(&self) -> &str {
        "help"
    }

    fn process_params(&self, cdmp: &mut CDMP, _params: Iter<String>) -> Result<(), String> {
        Ok(cdmp.print_help())
    }

    fn get_help(&self) -> (&str, &str) {
        ("", "Print this help message")
    }
}

impl ModuleCommand for ExitCommand {
    fn get_keyword(&self) -> &str {
        "exit"
    }

    fn process_params(&self, cdmp: &mut CDMP, _params: Iter<String>) -> Result<(), String> {
        if cdmp.current_modules.len() > 1 {
            cdmp.current_modules.pop();
            cdmp.refresh_prompt_prefix();
        };
        Ok(())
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
    pub fn new() -> Rc<RootModule> {
        Rc::new(RootModule {})
    }
}

impl Module for RootModule {
    fn get_name(&self) -> &str {
        ""
    }

    fn get_commands(&self) -> Vec<Rc<dyn ModuleCommand>> {
        vec![
            Rc::new(AddFileCommand {}),
            Rc::new(NextTrackCommand {}),
            Rc::new(PlayCommand {}),
            Rc::new(PauseCommand {}),
            Rc::new(PreviousTrackCommand {}),
            Rc::new(StopCommand {}),
            Rc::new(QuitCommand {}),
            Rc::new(HelpCommand {}),
            Rc::new(ExitCommand {}),
        ]
    }

    /**
     * Description for the root module
     */
    fn get_description(&self) -> &str {
        "Root module"
    }

    fn get_children(&self) -> Vec<Rc<dyn Module>> {
        vec![Playlist::new()]
    }
}
