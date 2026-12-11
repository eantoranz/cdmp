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

    fn check_directory_exists() -> Result<(), String> {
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
        Config::check_directory_exists().unwrap();
        let conf = Ini::load_from_file(Config::get_filename());

        let history = match conf {
            Ok(config) => {
                let history_line = config
                    .section::<String>(None)
                    .and_then(|section| section.get("history"))
                    .unwrap_or("");
                history_line
                    .split('\n')
                    .map(|it| it.to_string())
                    .collect::<Vec<String>>()
            }
            Err(_) => Vec::new(),
        };

        Config { history }
    }

    pub fn get_history(&self) -> Vec<String> {
        self.history.clone()
    }

    pub fn set_history(&mut self, history: Vec<String>) {
        self.history = history;
    }

    pub fn save(&self) -> Result<(), String> {
        Self::check_directory_exists()?;
        let mut conf = Ini::new();

        let history_length = min(50, self.history.len()); // up to 50 lines

        conf.with_section(None::<String>)
            .add("history", self.history[..history_length].join("\n"));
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
        vec![]
    }
}
