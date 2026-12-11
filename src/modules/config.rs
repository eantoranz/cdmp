/*
 * Copyright (c) 2026 Edmundo Carmona Antoranz
 * Released under the terms of GPLv3
 *
 * Released as part of cdmp
 */
use crate::CDMP;
use crate::modules::{Module, ModuleCommand};
use ini::Ini;
use std::cmp::min;
use std::fs;
use std::rc::Rc;
use std::slice::Iter;

pub struct Config {
    history: Vec<String>,
    music_directories: Vec<String>,
}

impl Config {
    fn get_directory() -> String {
        format!(
            "{}/.local/share/cdmp",
            std::env::home_dir().unwrap().display()
        )
        .into()
    }

    fn get_filename() -> String {
        format!("{}/cdmp.conf", Config::get_directory()).into()
    }

    fn check_config_directory_exists() -> Result<(), String> {
        let directory = Config::get_directory();
        let create_dir = match fs::exists(directory.clone()) {
            Ok(exists) => !exists,
            Err(_) => true,
        };
        if create_dir {
            fs::create_dir(directory).or_else(|e| Err(e.to_string()))?;
        }
        Ok(())
    }

    pub fn new() -> Config {
        Config::check_config_directory_exists().unwrap();
        let conf = Ini::load_from_file(Config::get_filename());

        let (history, music_directories) = match conf {
            Ok(config) => {
                let main_section = config.section::<String>(None);

                let history_line = main_section
                    .and_then(|section| section.get("history"))
                    .unwrap_or("");
                let music_directories = main_section
                    .and_then(|section| section.get("music_directories"))
                    .unwrap_or("");
                (
                    history_line
                        .split('\n')
                        .map(|it| it.to_string())
                        .collect::<Vec<String>>(),
                    music_directories
                        .split('\n')
                        .map(|it| it.to_string())
                        .collect::<Vec<String>>(),
                )
            }
            Err(_) => (Vec::new(), Vec::new()),
        };

        Config {
            history,
            music_directories,
        }
    }

    pub fn get_history(&self) -> Vec<String> {
        self.history.clone()
    }

    pub fn get_music_directories(&self) -> Vec<String> {
        self.music_directories.clone()
    }

    pub fn add_music_directory(&mut self, music_directory: String) -> Result<(), String> {
        // we make sure the directory exists
        let directory_exists = match fs::exists(music_directory.clone()) {
            Ok(exists) => exists,
            Err(err) => {
                return Err(format!(
                    "Error checking if directory {} exist: {}",
                    music_directory,
                    err.to_string()
                ));
            }
        };
        if directory_exists {
            self.music_directories.push(music_directory);
            Ok(())
        } else {
            Err(format!("Directory {} does not exist", music_directory))
        }
    }

    pub fn remove_music_directory(&mut self, music_directory: String) -> Result<(), String> {
        match self
            .music_directories
            .iter()
            .position(|it| it.eq(&music_directory))
        {
            None => Err(format!(
                "Directory {} does not exist in music directories",
                music_directory
            )),
            Some(index) => {
                self.music_directories.remove(index);
                Ok(())
            }
        }
    }

    pub fn set_history(&mut self, history: Vec<String>) {
        self.history = history;
    }

    pub fn save(&self) -> Result<(), String> {
        Self::check_config_directory_exists()?;
        let mut conf = Ini::new();

        let history_length = min(50, self.history.len()); // up to 50 lines

        conf.with_section(None::<String>)
            .add(
                "history",
                self.history[..history_length].join("\n").trim_start(),
            )
            .add(
                "music_directories",
                self.music_directories.join("\n").trim_start(),
            );
        conf.write_to_file(Config::get_filename())
            .or_else(|err| Err(err.to_string()))?;
        Ok(())
    }
}

struct Save {}

impl ModuleCommand for Save {
    fn get_keyword(&self) -> &str {
        "save"
    }

    fn process_params(&self, cdmp: &mut CDMP, _params: Iter<String>) -> Result<(), String> {
        cdmp.config.save()?;
        cdmp.write_on_board("Configuration has been saved");
        Ok(())
    }

    fn get_help(&self) -> (&str, &str) {
        ("", "Save current configuration")
    }
}

pub struct ConfigModule {}

impl ConfigModule {
    pub fn new() -> Rc<Self> {
        Rc::new(ConfigModule {})
    }
}

impl Module for ConfigModule {
    fn get_name(&self) -> &str {
        "config"
    }

    fn get_commands(&self) -> Vec<Rc<dyn ModuleCommand>> {
        vec![Rc::new(Save {})]
    }

    fn get_description(&self) -> &str {
        "CDMP configuration"
    }

    fn get_children(&self) -> Vec<Rc<dyn Module>> {
        vec![Rc::new(MusicDirectoriesModule {})]
    }
}

struct MusicDirectoriesModule {}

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
