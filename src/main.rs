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
use std::time::Duration;
use std::{fs, thread};

mod args;
mod modules;
mod player;
mod ui;

pub mod tests;

use crate::args::Args;
use crate::modules::Module;
use crate::modules::root::RootModule;
use crate::player::{CdmpTrack, Player, PlayerState};
use crate::ui::UI;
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
    quitting: Arc<Mutex<bool>>,
}

impl CDMP {
    fn new() -> CDMP {
        let args = Args::parse();
        let current_modules: Vec<Rc<dyn Module>> = vec![RootModule::new()];
        let player = Player::new();
        let ui: UI = UI::new();
        CDMP {
            args,
            current_modules,
            ui,
            player,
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

    fn run(&mut self) {
        let shortcuts: Vec<(String, String)> = vec![
            ("^R".into(), "Previous".into()),
            ("^T".into(), "Next".into()),
            ("^P".into(), "Play/Pause".into()),
            ("^S".into(), "Stop".into()),
            ("^H".into(), "Help".into()),
        ];
        self.ui
            .board()
            .lock()
            .unwrap()
            .set_shortcuts(shortcuts, &self.ui.terminal().lock().unwrap());
        let (green, reset_attributes) = {
            let terminal_arc = self.ui.terminal();
            let terminal = terminal_arc.lock().unwrap();
            (terminal.color_green(), terminal.reset_all_attributes())
        };
        self.write_on_board(format!("Welcome to {}CDMP{}!", green, reset_attributes).as_str());
        self.write_on_board(
            format!(
                "Submitting {}'help'{} is a good starting point.",
                green, reset_attributes
            )
            .as_str(),
        );
        info!("Running CDMP");
        self.run_state_tracker();
        self.exec_modules();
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
                    match CDMP::autocomplete(self.current_modules.clone(), prompt) {
                        Ok(options) => {
                            if options.len() > 1 {
                                self.write_on_board(options.join(" ").as_str());
                            }
                            self.ui.prompt().lock().unwrap().set_autocomplete(options);
                        }
                        Err(err) => self.write_error_on_board(
                            format!("Error triggering autocomplete: {}", err).as_str(),
                        ),
                    }
                }
                PromptEvent::NewLine(command) => {
                    self.write_on_board(command.as_str());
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
        let (green, reset_attributes) = {
            let terminal = self.ui.terminal();
            let locked_terminal = terminal.lock().unwrap();
            (
                locked_terminal.color_green(),
                locked_terminal.reset_all_attributes(),
            )
        };
        for child in children_modules {
            self.write_on_board(
                format!(
                    "{}{}{} {}",
                    green,
                    child.get_name(),
                    reset_attributes,
                    child.get_description()
                )
                .as_str(),
            );
        }
    }

    fn print_module_help(&self, module: &Rc<dyn Module>) {
        let (green, reset_attributes) = {
            let terminal = self.ui.terminal();
            let locked_terminal = terminal.lock().unwrap();
            (
                locked_terminal.color_green(),
                locked_terminal.reset_all_attributes(),
            )
        };
        self.write_on_board(
            format!(
                "Module {}{}{} help: {}{}{}",
                green,
                module.get_name(),
                reset_attributes,
                green,
                module.get_description(),
                reset_attributes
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
                    green,
                    help_key,
                    reset_attributes,
                    " ".repeat(max_key_length - help_key.len() + 1),
                    help.1
                )
                .as_str(),
            );
        }
    }

    fn autocomplete(
        current_modules: Vec<Rc<dyn Module>>,
        prompt: String,
    ) -> Result<Vec<String>, String> {
        // first catches to avoid easy problems
        if current_modules.is_empty() {
            // this should not happen but just in case
            return Ok(vec![]);
        }
        let trimmed_prompt = prompt.trim();
        // do we have a command already
        let pieces = shellwords::split(&trimmed_prompt).or_else(|err| Err(err.to_string()))?;
        // do we have at least a command?
        let mut res = vec![];
        if pieces.is_empty() || pieces.len() == 1 && prompt.chars().last().unwrap() != ' ' {
            // writing the command
            let command_piece = match pieces.is_empty() {
                true => "",
                false => pieces[0].as_str(),
            };
            // we are on the command.... let's see what are the current options
            for module in current_modules.iter().rev() {
                // commands going backwards
                for command in module.get_commands() {
                    if command.get_keyword().starts_with(command_piece) {
                        // this is a possibility
                        res.push(command.get_keyword().to_string());
                    }
                }
            }
            // let's also add the children modules of the current module
            for child_module in current_modules.iter().last().unwrap().get_children() {
                if child_module.get_name().starts_with(command_piece) {
                    res.push(child_module.get_name().to_string());
                }
            }
        } else {
            // there is at least a command _and_ we got a tab
            let path = if pieces.len() == 1 {
                // starting to write first argument after writing the command
                // we should list everything from what we have in the current directory
                "./"
            } else if prompt.chars().last().unwrap() == ' ' {
                // FIXME I guess this will not be happy to work with strings that had "\ "
                "./"
            } else {
                // a path is being written right now
                pieces.last().unwrap()
            };
            // let's list what we have in this path

            let directory = if path.ends_with('/') {
                path
            } else {
                let metadata = fs::metadata(path);
                let is_directory = metadata.map(|md| md.is_dir()).unwrap_or(false);
                if is_directory {
                    path
                } else {
                    // let's get the last position of /
                    let last_index_slash = path.rfind('/').unwrap_or(path.len() - 1);
                    path[..last_index_slash].as_str()
                }
            };

            match fs::read_dir(directory) {
                Ok(dir) => {
                    for file in dir {
                        let item_path = file.unwrap().path().as_path().display().to_string();
                        if !item_path.starts_with(path) {
                            continue;
                        }
                        res.push(item_path);
                    }
                }
                Err(_) => {
                    // failed to read, it's ok, we do not add anything to autocomplete
                }
            }
        }
        res.sort();
        Ok(res)
    }
}

fn setup_logger() {
    env_logger::Builder::from_env(Env::default()).init();
}

/**
 * Read input from user until a command is specified
 */
fn main() {
    setup_logger();
    let mut cdmp = CDMP::new();
    cdmp.run();
    // if we are over here, we are done
    println!();
    let (green, reset_all_attributes, clear_line_to_the_right) = {
        let terminal = cdmp.ui.terminal();
        let locked_terminal = terminal.lock().unwrap();
        (
            locked_terminal.color_green(),
            locked_terminal.reset_all_attributes(),
            locked_terminal.clear_line_to_the_right(),
        )
    };
    println!(
        "Thanks for using {}CDMP{}{}",
        green, reset_all_attributes, clear_line_to_the_right
    );
}
