#![feature(str_split_remainder)]
#![feature(str_as_str)]
/*
 * Copyright (c) 2026 Edmundo Carmona Antoranz
 * Released under the terms of GPLv3
 *
 * Released as part of cdmp
 */
use env_logger::Env;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

mod args;
mod library;
mod modules;
mod player;
mod ui;

pub mod tests;

use crate::args::Args;
use crate::library::Library;
use crate::modules::Module;
use crate::modules::config::Config;
use crate::modules::root::RootModule;
use crate::player::{CdmpTrack, Player, PlayerState};
use crate::ui::UI;
use crate::ui::autocomplete::autocomplete;
use crate::ui::terminal::Terminal;
use clap::Parser;
use log::{debug, info, trace};
use ui::prompt::PromptEvent;

/**
 * When the app starts, it only has the Root module
 */
struct CDMP {
    args: Args,
    current_modules: Vec<Rc<dyn Module>>,
    ui: UI,
    player: Arc<Mutex<Player>>,
    library: Library,
    config: Config,
    quitting: Arc<Mutex<bool>>,
}

impl CDMP {
    fn new() -> CDMP {
        let args = Args::parse();
        let current_modules: Vec<Rc<dyn Module>> = vec![RootModule::new()];
        let player = Player::new();
        let config = Config::new();
        let ui: UI = UI::new(config.get_history());
        let library = Library::new();
        CDMP {
            args,
            current_modules,
            ui,
            player,
            library,
            config,
            quitting: Arc::new(Mutex::new(false)),
        }
    }

    fn quit(&mut self) {
        info!("Quitting CDMP");
        *self.quitting.lock().unwrap() = true; // set it to be quitting
    }

    fn write_on_board(&self, message: &str) {
        self.ui
            .board()
            .lock()
            .unwrap()
            .write(message, self.ui.terminal())
    }

    fn write_error_on_board(&self, message: &str) {
        self.ui
            .board()
            .lock()
            .unwrap()
            .write_error(message, self.ui.terminal())
    }

    fn run_state_tracker(&self) {
        let board = self.ui.board();
        let player = self.player.clone();
        let terminal = self.ui.terminal();
        let quitting = self.quitting.clone();
        thread::spawn(move || {
            let mut last_state = "".to_string();
            while !*quitting.lock().unwrap() {
                match player.lock().unwrap().get_state() {
                    state => {
                        let current_state = match state {
                            PlayerState::Playing(info, paused) => {
                                let mut res = info;
                                if paused {
                                    res += " (paused)";
                                }
                                res
                            }
                            PlayerState::Stopped => "Stopped".to_string(),
                        };
                        if last_state != current_state {
                            let locked_terminal = terminal.lock().unwrap();
                            board
                                .lock()
                                .unwrap()
                                .set_state(current_state.clone(), &locked_terminal);
                            last_state = current_state;
                        }
                    }
                }
                thread::sleep(Duration::from_millis(200));
            }
            debug!("Stopped state tracker");
        });
    }

    fn process_shortcut(&self, shortcut: char) -> Result<(), String> {
        match shortcut {
            '\u{10}' => self.player.lock().unwrap().play_pause(), // ^P
            '\u{12}' => self.player.lock().unwrap().prev(),       // ^R
            '\u{14}' => self.player.lock().unwrap().next(),       // ^T
            '\u{15}' => Ok(self.player.lock().unwrap().stop()),   // ^U
            '\u{17}' => Ok(self.print_help()),                    // ^W
            _ => Err(format!("Unknown shortcut: {}", shortcut)),
        }
    }

    fn run(&mut self) {
        let shortcuts: Vec<(char, String, String)> = vec![
            // TODO can we connect with the _real_ actions we want to carry out instead of having separate handlers?
            ('\u{10}', "^P".into(), "Play/Pause".into()),
            ('\u{12}', "^R".into(), "Previous".into()),
            ('\u{14}', "^T".into(), "Next".into()),
            ('\u{15}', "^U".into(), "Stop".into()),
            ('\u{17}', "^W".into(), "Help".into()),
        ];
        self.ui.set_shortcuts(shortcuts);
        self.write_on_board(
            format!(
                "Welcome to {}CDMP{}!",
                Terminal::color_green(),
                Terminal::reset_all_attributes()
            )
            .as_str(),
        );
        self.write_on_board(
            format!(
                "Submitting {}'help'{} is a good starting point.",
                Terminal::color_green(),
                Terminal::reset_all_attributes()
            )
            .as_str(),
        );

        self.write_on_board("Loading music files in library");
        for directory in self.config.get_music_directories() {
            self.library.add_directory(directory).unwrap_or_else(|err| {
                self.write_error_on_board(
                    format!("Error adding directory into music library: {}", err).as_str(),
                );
            })
        }
        self.write_on_board("Finished loading music files in library");
        self.write_on_board(
            format!("Total music files in library: {}", self.library.len()).as_str(),
        );
        self.write_on_board("");

        info!("Running CDMP");
        self.run_state_tracker();
        self.exec_modules();

        // we are going out now
        self.config
            .set_history(self.ui.prompt().lock().unwrap().get_history());
        self.config.save().unwrap()
    }

    fn refresh_prompt_prefix(&mut self) {
        let mut prefix = "".into();
        for module in self.current_modules.iter() {
            prefix += format!("{}/", module.get_name()).as_str();
        }
        self.ui
            .prompt()
            .lock()
            .unwrap()
            .set_prefix(prefix, &self.ui.terminal().lock().unwrap());
    }

    fn write_prompt(&self) {
        self.ui
            .prompt()
            .lock()
            .unwrap()
            .write_prompt(&self.ui.terminal().lock().unwrap());
    }

    /**
     * Run the current modules
     */
    fn exec_modules(&mut self) {
        self.refresh_prompt_prefix();
        if !self.args.files.is_empty() {
            let mut player = self.player.lock().unwrap();
            self.args.files.clone().iter().for_each(|file| {
                let filename = file.display().to_string();
                match CdmpTrack::new(filename.clone()) {
                    Ok(track) => {
                        player.add_to_playlist(track);
                    }
                    Err(err) => {
                        self.write_error_on_board(
                            format!(
                                "Could not load file {} in playlist: {}",
                                filename.clone(),
                                err
                            )
                            .as_str(),
                        );
                    }
                }
            });
            player
                .play()
                .unwrap_or_else(|err| self.write_error_on_board(err.as_str()));
        }
        while !*self.quitting.lock().unwrap() {
            // print the prompt
            self.write_prompt(); // this flushes already

            let prompt_event = self
                .ui
                .prompt()
                .lock()
                .unwrap()
                .next_event(self.ui.terminal());
            match prompt_event {
                PromptEvent::Error(err) => {
                    self.write_error_on_board(
                        format!("Error reading from prompt: {}", err).as_str(),
                    );
                }
                PromptEvent::KeyPressed(_s, _c) => self.write_prompt(),
                PromptEvent::Tab(prompt) => {
                    match autocomplete(self.current_modules.clone(), prompt) {
                        Ok(options) => {
                            if options.len() > 1 {
                                let names: Vec<String> =
                                    options.iter().map(|item| item.name.clone()).collect();
                                self.write_on_board(names.join(" ").as_str());
                            }
                            self.ui.prompt().lock().unwrap().set_autocomplete(options);
                        }
                        Err(err) => self.write_error_on_board(
                            format!("Error triggering autocomplete: {}", err).as_str(),
                        ),
                    }
                }
                PromptEvent::Shortcut(shortcut) => match self.process_shortcut(shortcut) {
                    Ok(_) => (),
                    Err(err) => self.write_error_on_board(err.as_str()),
                },
                PromptEvent::NewLine(command) => {
                    self.write_on_board(
                        format!(
                            "Command: {}{}{}",
                            Terminal::color_green(),
                            command,
                            Terminal::reset_all_attributes()
                        )
                        .as_str(),
                    );
                    debug!("Command from prompt: {}", command);
                    match shellwords::split(command.as_str()) {
                        Err(e) => {
                            self.write_error_on_board(
                                format!("Error parsing command: {}", e).as_str(),
                            );
                        }
                        Ok(pieces) => {
                            if pieces.is_empty() {
                                self.write_error_on_board("No command provided");
                                self.write_on_board("")
                            } else {
                                let mut result: Option<Result<(), String>> = None;
                                let action = pieces[0].clone();
                                let params = pieces[1..].to_vec();
                                debug!("Action: {}", action);
                                debug!("Params: {}", params.join(","));
                                // try module commands first
                                for module in self.current_modules.clone().iter().rev() {
                                    let module_commands = module.get_commands();
                                    debug!(
                                        "Commands from module {}: {}",
                                        module.get_name(),
                                        module_commands.len()
                                    );
                                    for module_command in module_commands {
                                        trace!("Checking against {}", module_command.get_keyword());
                                        if action == module_command.get_keyword() {
                                            // gotta run this command
                                            result = Some(
                                                module_command.process_params(self, params.iter()),
                                            );
                                            break;
                                        }
                                    }
                                    if result.is_some() {
                                        break;
                                    }
                                }
                                match result {
                                    Some(result) => match result {
                                        Ok(_) => {}
                                        Err(err) => self.write_error_on_board(err.as_str()),
                                    },
                                    None => {
                                        // does a module match?
                                        let children_modules =
                                            self.current_modules.last().unwrap().get_children();
                                        match children_modules
                                            .iter()
                                            .find(|module| module.get_name() == action)
                                        {
                                            Some(selected_module) => {
                                                self.current_modules.push(selected_module.clone());
                                                self.refresh_prompt_prefix();
                                            }
                                            None => {
                                                self.write_error_on_board(
                                                    format!("Unknown command: {}", pieces[0])
                                                        .as_str(),
                                                );
                                                self.write_error_on_board(
                                                    "Consider running 'help'",
                                                );
                                            }
                                        }
                                    }
                                }
                                self.write_on_board("")
                            };
                        }
                    }
                }
            }
        }
    }
    fn print_help(&self) {
        // we print the help of all the modules that are loaded at the moment
        for module in self.current_modules.iter() {
            self.print_module_help(module);
            self.write_on_board("");
        }
        let children_modules = self.current_modules.last().unwrap().get_children();
        self.write_on_board("Available children modules:");
        for child in children_modules {
            self.write_on_board(
                format!(
                    "{}{}{} {}",
                    Terminal::color_green(),
                    child.get_name(),
                    Terminal::reset_all_attributes(),
                    child.get_description()
                )
                .as_str(),
            );
        }
    }

    fn print_module_help(&self, module: &Rc<dyn Module>) {
        self.write_on_board(
            format!(
                "Module {}{}{} help: {}{}{}",
                Terminal::color_green(),
                module.get_name(),
                Terminal::reset_all_attributes(),
                Terminal::color_green(),
                module.get_description(),
                Terminal::reset_all_attributes(),
            )
            .as_str(),
        );
        let mut commands = module.get_commands();
        commands.sort_by_key(|it| it.get_keyword().to_string());
        let max_key_length = commands
            .iter()
            .map(|command| {
                command.get_keyword().len()
                    + match command.get_help().0.len() {
                        0 => 0,
                        other => 1 + other,
                    }
            })
            .max()
            .or(Some(0))
            .unwrap();
        for command in commands {
            let help = command.get_help();
            let mut help_key = command.get_keyword().to_string();
            if !help.0.is_empty() {
                help_key = format!("{} {}", help_key, help.0).to_string()
            };
            self.write_on_board(
                format!(
                    "{}{}{}{}{}",
                    Terminal::color_green(),
                    help_key,
                    Terminal::reset_all_attributes(),
                    " ".repeat(max_key_length - help_key.len() + 1),
                    help.1
                )
                .as_str(),
            );
        }
    }
}

fn setup_logger() {
    env_logger::Builder::from_env(Env::default()).init();
}

fn main() {
    setup_logger();
    let mut cdmp = CDMP::new();
    cdmp.run();
    // if we are over here, we are done
    println!();
    println!(
        "Thanks for using {}CDMP{}{}",
        Terminal::color_green(),
        Terminal::reset_all_attributes(),
        cdmp.ui.terminal().lock().unwrap().clear_line_to_the_right()
    );
}
