#![feature(str_split_remainder)]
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
mod modules;
mod player;
mod ui;

use crate::args::Args;
use crate::modules::Module;
use crate::modules::root::RootModule;
use crate::player::{Player, PlayerState};
use crate::ui::board::Board;
use crate::ui::terminal::Terminal;
use clap::Parser;
use log::{debug, info, trace};
use ui::prompt::{Prompt, PromptEvent};

enum CdmpCommand {
    AddFile(String),
    _DoNothing(),
    ExitModule(),
    NextTrack(),
    Pause(),
    Play(),
    PlaylistClear(),
    PlaylistList(),
    PreviousTrack(),
    PrintHelp(),
    Quit(),
    Stop(),
}

/**
 * When the app starts, it only has the Root module
 */
struct CDMP {
    args: Args,
    current_modules: Vec<Rc<dyn Module>>,
    terminal: Arc<Mutex<Terminal>>,
    board: Arc<Mutex<Board>>,
    prompt: Prompt,
    player: Arc<Mutex<Player>>,
    quitting: Arc<Mutex<bool>>,
}

impl CDMP {
    fn new() -> CDMP {
        let args = Args::parse();
        let current_modules: Vec<Rc<dyn Module>> = vec![RootModule::new()];
        let board = Arc::new(Mutex::new(Board::new())); // at this point we have not created the terminal yet
        let terminal = Terminal::new();
        let prompt = Prompt::new();
        let player = Player::new();
        CDMP {
            args,
            current_modules,
            terminal,
            board,
            prompt,
            player,
            quitting: Arc::new(Mutex::new(false)),
        }
    }

    fn quit(&mut self) {
        info!("Quitting CDMP");
        *self.quitting.lock().unwrap() = true; // set it to be quitting
    }

    fn write_on_board(&self, message: &str) {
        self.board
            .lock()
            .unwrap()
            .write(message, self.terminal.clone())
    }

    fn write_error_on_board(&self, message: &str) {
        self.board
            .lock()
            .unwrap()
            .write_error(message, self.terminal.clone())
    }

    fn run_state_tracker(&self) {
        let board = self.board.clone();
        let player = self.player.clone();
        let terminal = self.terminal.clone();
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
        let (green, reset_attributes) = {
            let terminal = self.terminal.lock().unwrap();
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
        self.prompt
            .set_prefix(prefix, &self.terminal.lock().unwrap());
    }

    fn write_prompt(&self) {
        self.prompt.write_prompt(&self.terminal.lock().unwrap());
    }

    /**
     * Run the current modules
     */
    fn exec_modules(&mut self) {
        self.refresh_prompt_prefix();
        if !self.args.files.is_empty() {
            let mut player = self.player.lock().unwrap();
            self.args.files.clone().iter().for_each(|file| {
                match player.add_to_playlist(file.display().to_string()) {
                    Ok(_) => {}
                    Err(e) => {
                        self.write_error_on_board(
                            format!(
                                "Could not load file {} to playlist: {}",
                                file.display().to_string(),
                                e
                            )
                            .as_str(),
                        );
                    }
                }
            });
            player
                .play()
                .unwrap_or_else(|err| self.write_error_on_board(err.to_string().as_str()));
        }
        while !*self.quitting.lock().unwrap() {
            // print the prompt
            self.write_prompt(); // this flushes already

            let prompt_event = self.prompt.next_event(self.terminal.clone());
            match prompt_event {
                PromptEvent::Error(err) => {
                    self.write_error_on_board(
                        format!("Error reading from prompt: {}", err).as_str(),
                    );
                }
                PromptEvent::KeyPressed(_s, _c) => self.write_prompt(),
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
                                let mut result: Option<Result<CdmpCommand, String>> = None;
                                let action = pieces[0].clone();
                                let params = pieces[1..].to_vec();
                                debug!("Action: {}", action);
                                debug!("Params: {}", params.join(","));
                                // try module commands first
                                for module in self.current_modules.iter().rev() {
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
                                            result =
                                                Some(module_command.process_params(params.clone()));
                                            break;
                                        }
                                    }
                                    if result.is_some() {
                                        break;
                                    }
                                }
                                match result {
                                    Some(result) => match result {
                                        Ok(command) => match self.process_command(command) {
                                            Ok(_) => {}
                                            Err(err) => self.write_error_on_board(err.as_str()),
                                        },
                                        Err(error) => self.write_error_on_board(error.as_str()),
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
                            };
                        }
                    }
                }
            }
        }
    }

    fn process_command(&mut self, command: CdmpCommand) -> Result<(), String> {
        match command {
            CdmpCommand::AddFile(filepath) => self.player.lock().unwrap().add_to_playlist(filepath),
            CdmpCommand::_DoNothing() => Ok(()),
            CdmpCommand::ExitModule() => Ok(if self.current_modules.len() > 1 {
                self.current_modules.pop();
                self.refresh_prompt_prefix()
            }),
            CdmpCommand::NextTrack() => self.player.lock().unwrap().next(),
            CdmpCommand::Pause() => Ok(self.player.lock().unwrap().pause()),
            CdmpCommand::Play() => self.player.lock().unwrap().play(),
            CdmpCommand::PlaylistClear() => Ok(self.clear_playlist()),
            CdmpCommand::PlaylistList() => Ok(self.list_playlist()),
            CdmpCommand::PreviousTrack() => self.player.lock().unwrap().prev(),
            CdmpCommand::Quit() => Ok(self.quit()),
            CdmpCommand::Stop() => Ok(self.player.lock().unwrap().stop()),
            CdmpCommand::PrintHelp() => Ok(self.print_help()),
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
            let terminal = self.terminal.lock().unwrap();
            (terminal.color_green(), terminal.reset_all_attributes())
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
        self.write_on_board("");
    }

    fn print_module_help(&self, module: &Rc<dyn Module>) {
        let (green, reset_attributes) = {
            let terminal = self.terminal.lock().unwrap();
            (terminal.color_green(), terminal.reset_all_attributes())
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

    fn list_playlist(&mut self) {
        for track in self.player.lock().unwrap().get_playlist().iter() {
            self.write_on_board(
                format!(
                    "{} - {} ({})",
                    track.0.as_str(),
                    track.1.as_str(),
                    track.2.as_str()
                )
                .as_str(),
            );
        }
    }

    fn clear_playlist(&mut self) {
        self.player.lock().unwrap().clear();
        self.write_on_board("List has been cleared");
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
    ui::terminal::setup();
    let mut cdmp = CDMP::new();
    cdmp.run();
    // if we are over here, we are done
    println!();
    println!("Thanks for using CDMP");
    ui::terminal::unset();
}
