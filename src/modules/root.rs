/*
 * Copyright (c) 2026 Edmundo Carmona Antoranz
 * Released under the terms of GPLv3
 *
 * Released as part of cdmp
 */
use crate::CDMP;
use crate::modules::config::ConfigModule;
use crate::modules::playlist::Playlist;
use crate::modules::{Module, ModuleCommand};
use crate::player::{CdmpTrack, PlayerState};
use glob::glob;
use std::fs::metadata;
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

impl ModuleCommand for AddFileCommand {
    fn get_keyword(&self) -> &str {
        "add"
    }

    fn process_params(&self, cdmp: &mut CDMP, params: Iter<String>) -> Result<(), String> {
        let mut parsed_params: Vec<String> = vec![];
        for param in params {
            let mut use_orig_param = true; // if there is no globbing involved, we use the original filename
            if let Some(_) = param.find('*') {
                // not the only option but let's keep it simple for the time being
                // there is some globbing involved
                if let Ok(glob_result) = glob(param) {
                    for entry in glob_result {
                        if let Ok(path) = entry {
                            use_orig_param = false;
                            parsed_params.push(path.to_str().unwrap().to_string());
                        }
                    }
                }
            }
            if use_orig_param {
                parsed_params.push(param.to_string());
            }
        }

        let mut tracks = vec![];
        for file in parsed_params.iter() {
            match metadata(file) {
                Ok(metadata) => {
                    if !metadata.is_file() {
                        continue;
                    }
                }
                Err(err) => {
                    // could not get metadata for file
                    cdmp.write_error_on_board(
                        format!("Could not get FS metadata for file {}: {}", file, err).as_str(),
                    );
                    continue;
                }
            }
            match CdmpTrack::new(file.clone()) {
                Ok(track) => {
                    tracks.push(track);
                }
                Err(err) => cdmp.write_error_on_board(
                    format!(
                        "Error loading track from filename {}: {}",
                        file,
                        err.as_str()
                    )
                    .as_str(),
                ),
            }
        }
        for track in tracks {
            let filename = track.filename.clone();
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

struct SearchCommand {}

impl ModuleCommand for SearchCommand {
    fn get_keyword(&self) -> &str {
        "search"
    }

    fn process_params(&self, cdmp: &mut CDMP, params: Iter<String>) -> Result<(), String> {
        let add = params.clone().any(|x| x == "--add");
        let replace = params.clone().any(|x| x == "--replace");
        if add && replace {
            return Err("Cannot use --add and --replace at the same time".to_string());
        }
        let res = cdmp.library.search(params.cloned().collect::<Vec<_>>());
        if add || replace {
            let mut player = cdmp.player.lock().unwrap();
            let is_playing = match player.get_state() {
                PlayerState::Playing(_, _) => true,
                _ => false,
            };
            if replace {
                player.clear();
            }
            for track in res.clone() {
                player.add_to_playlist(track)
            }
            if is_playing {
                player.play().unwrap_or_else(|err| {
                    cdmp.write_error_on_board(format!("Could not start player: {}", err).as_str())
                })
            }
        }
        let res_len = res.len();
        for track in res.clone() {
            cdmp.write_on_board(
                format!(
                    "track: {} - {} ({})",
                    track.artist.unwrap_or("Unknown Artist".into()),
                    track.title.unwrap_or("Unknown Title".into()),
                    track.filename
                )
                .as_str(),
            );
        }
        cdmp.write_on_board(format!("Search results: {} files", res_len).as_str());
        Ok(())
    }

    fn get_help(&self) -> (&str, &str) {
        ("[--add] [--replace]", "search music library")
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
            Rc::new(ExitCommand {}),
            Rc::new(HelpCommand {}),
            Rc::new(NextTrackCommand {}),
            Rc::new(PlayCommand {}),
            Rc::new(PauseCommand {}),
            Rc::new(PreviousTrackCommand {}),
            Rc::new(SearchCommand {}),
            Rc::new(StopCommand {}),
            Rc::new(QuitCommand {}),
        ]
    }

    /**
     * Description for the root module
     */
    fn get_description(&self) -> &str {
        "Root module"
    }

    fn get_children(&self) -> Vec<Rc<dyn Module>> {
        vec![ConfigModule::new(), Playlist::new()]
    }
}
