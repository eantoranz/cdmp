#![feature(str_split_remainder)]
/*
 * Copyright 2026 Edmundo Carmona Antoranz
 * Released under the terms of GPLv3
 *
 * Released as part of cdmp
 */
use env_logger::Env;
use std::sync::{Arc, Mutex};

mod args;
mod modules;
mod player;
mod ui;

use crate::args::Args;
use crate::modules::Module;
use crate::modules::root::RootModule;
use crate::player::Player;
use crate::ui::board::Board;
use crate::ui::terminal::Terminal;
use clap::Parser;
use log::{debug, error, info};
use ui::prompt::{Prompt, PromptEvent};

enum CdmpCommand {
    _DoNothing(),
    ExitModule(),
    PlayFile(String),
    PrintHelp(),
    Quit(),
    Stop(),
}

/**
 * When the app starts, it only has the Root module
 */
struct CDMP {
    args: Args,
    current_modules: Vec<Box<dyn Module>>,
    terminal: Arc<Mutex<Terminal>>,
    board: Board,
    prompt: Prompt,
    player: Player,
    quitting: bool,
}

impl CDMP {
    fn new() -> CDMP {
        let args = Args::parse();
        let current_modules: Vec<Box<dyn Module>> = vec![RootModule::new()];
        let terminal = Terminal::new();
        let board = Board::new();
        let prompt = Prompt::new();
        let player = Player::new();
        CDMP {
            args,
            current_modules,
            terminal,
            board,
            prompt,
            player,
            quitting: false,
        }
    }

    fn quit(&mut self) {
        self.quitting = true; // set it to be quitting
    }

    fn write_on_board(&self, message: &str) {
        self.board.write(message, &self.terminal.lock().unwrap())
    }

    fn write_error_on_board(&self, message: &str) {
        self.board
            .write_error(message, &self.terminal.lock().unwrap())
    }

    fn run(&mut self) {
        print!("{}", "\n".repeat(2)); // setting up "the board" space
        let (green, reset_attributes) = {
            let terminal = self.terminal.lock().unwrap();
            (terminal.color_green(), terminal.reset_all_attributes())
        };
        self.write_on_board(format!("Welcome to {}CDMP{}!", green, reset_attributes).as_str());
        self.write_on_board(
            format!(
                "Submitting {}'/help'{} is a good starting point.",
                green, reset_attributes
            )
            .as_str(),
        );
        info!("Running CDMP");
        self.exec_modules();
    }

    fn refresh_prompt_prefix(&mut self) {
        let mut prefix = self.current_modules[0].get_name().to_string();
        for module in self.current_modules[1..].iter() {
            prefix += format!("->{}", module.get_name()).as_str();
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
        let filepath = self
            .args
            .file
            .as_ref()
            .map(|file| file.display().to_string());
        filepath.map(|file| self.play_file(file));
        while !self.quitting {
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
                    // we should:
                    //- clean the current line (with prefix)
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
                                for module in self.current_modules.iter().rev() {
                                    let module_commands = module.get_commands();
                                    debug!(
                                        "Commands from module {}: {}",
                                        module.get_name(),
                                        module_commands.len()
                                    );
                                    for module_command in module_commands {
                                        debug!("Checking against {}", module_command.get_keyword());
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
                                        Ok(command) => self.process_command(command).unwrap(),
                                        Err(error) => self.write_error_on_board(error.as_str()),
                                    },
                                    None => {
                                        self.write_error_on_board(
                                            format!("Unknown command: {}", pieces[0]).as_str(),
                                        );
                                        self.write_error_on_board("Consider running '/help'");
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        self.player.quit().unwrap();
    }

    fn process_command(&mut self, command: CdmpCommand) -> Result<(), String> {
        match command {
            CdmpCommand::_DoNothing() => Ok(()),
            CdmpCommand::ExitModule() => {
                if self.current_modules.len() > 1 {
                    self.current_modules.pop();
                };
                Ok(())
            }
            CdmpCommand::PlayFile(filepath) => {
                self.play_file(filepath);
                Ok(())
            }
            CdmpCommand::Quit() => {
                self.quit();
                Ok(())
            }
            CdmpCommand::Stop() => self.player.stop().map(|_| self.set_state("Stopped".into())),
            CdmpCommand::PrintHelp() => {
                self.print_help();
                Ok(())
            }
        }
    }

    fn play_file(&mut self, filename: String) {
        match self.player.play_file(filename.clone()) {
            Err(err) => {
                error!("Playing file failed: {}", err);
                self.write_error_on_board(format!("Error playing file: {}", err).as_str());
            }
            Ok(_) => {
                info!("Playing file was ok");
                self.set_state(format!("Playing {}", filename));
            }
        }
    }

    fn set_state(&mut self, state: String) {
        self.board.set_state(state, &self.terminal.lock().unwrap());
    }

    fn print_help(&self) {
        // we print the help of all the modules that are loaded at the moment
        for module in self.current_modules.iter() {
            self.print_module_help(module);
            self.write_on_board("");
        }
    }

    fn print_module_help(&self, module: &Box<dyn Module>) {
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
        let commands = module.get_commands();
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
            .unwrap();
        for command in commands {
            let help = command.get_help();
            let mut help_key = command.get_keyword().to_string();
            if !help.0.is_empty() {
                help_key = format!("{} {}", help_key, help.0).to_string()
            };
            self.write_on_board(
                format!(
                    "{}{}{}:{}{}",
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
