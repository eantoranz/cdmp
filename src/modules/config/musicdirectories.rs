/*
 * Copyright (c) 2026 Edmundo Carmona Antoranz
 * Released under the terms of GPLv3
 *
 * Released as part of cdmp
 */
use crate::CDMP;
use crate::modules::{Module, ModuleCommand};
use std::rc::Rc;
use std::slice::Iter;

pub struct MusicDirectoriesModule {}

impl Module for MusicDirectoriesModule {
    fn get_name(&self) -> &str {
        "musicdirectories"
    }

    fn get_commands(&self) -> Vec<Rc<dyn ModuleCommand>> {
        vec![
            Rc::new(AddMusicDirectories {}),
            Rc::new(ListMusicDirectories {}),
            Rc::new(RemoveMusicDirectories {}),
        ]
    }

    fn get_description(&self) -> &str {
        "Manage music directories used in the library"
    }

    fn get_children(&self) -> Vec<Rc<dyn Module>> {
        vec![]
    }
}

struct ListMusicDirectories {}

impl ModuleCommand for ListMusicDirectories {
    fn get_keyword(&self) -> &str {
        "list"
    }

    fn process_params(&self, cdmp: &mut CDMP, _params: Iter<String>) -> Result<(), String> {
        for directory in cdmp.config.get_music_directories() {
            cdmp.write_on_board(directory.as_str());
        }
        Ok(())
    }

    fn get_help(&self) -> (&str, &str) {
        ("", "List directories used in the music library")
    }
}

struct AddMusicDirectories {}

impl ModuleCommand for AddMusicDirectories {
    fn get_keyword(&self) -> &str {
        "add"
    }

    fn process_params(&self, cdmp: &mut CDMP, params: Iter<String>) -> Result<(), String> {
        for directory in params {
            match cdmp.config.add_music_directory(directory.clone()) {
                Ok(_) => {
                    cdmp.library.add_directory(directory.clone()).unwrap();
                    cdmp.write_on_board(format!("Added music directory {}", directory).as_str())
                }
                Err(err) => cdmp.write_error_on_board(
                    format!("Could not add music directory {}: {}", directory, err).as_str(),
                ),
            }
        }
        Ok(())
    }

    fn get_help(&self) -> (&str, &str) {
        ("directory...", "Add directories used in the music library")
    }
}

struct RemoveMusicDirectories {}

impl ModuleCommand for RemoveMusicDirectories {
    fn get_keyword(&self) -> &str {
        "remove"
    }

    fn process_params(&self, cdmp: &mut CDMP, params: Iter<String>) -> Result<(), String> {
        for directory in params {
            match cdmp.config.remove_music_directory(directory.clone()) {
                Ok(_) => {
                    cdmp.library.remove_directory(directory.clone());
                    cdmp.write_on_board(format!("Removed music directory {}", directory).as_str())
                }
                Err(err) => cdmp.write_error_on_board(
                    format!("Could not remove music directory {}: {}", directory, err).as_str(),
                ),
            }
        }
        Ok(())
    }

    fn get_help(&self) -> (&str, &str) {
        ("directory...", "Add directories used in the music library")
    }
}
