/*
 * Copyright 2026 Edmundo Carmona Antoranz
 * Released under the terms of GPLv3
 *
 * Released as part of cdmp
 */
use crate::player::PlayerCommand::*;
use crate::ui::board;
use crate::ui::board::Board;
use log::debug;
use rodio::MixerDeviceSink;
use std::fs::File;
use std::io::BufReader;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, mpsc};
use std::thread;

pub enum PlayerCommand {
    PlayFile(String),
    Quit(),
    Stop(), // stop playing sounds
}

pub struct Player {
    _sink_handle: MixerDeviceSink, // we keep this so that rodio playing does not fall apart
    tx: Sender<PlayerCommand>,
}

impl Player {
    pub fn new(board: Arc<Mutex<Board>>) -> Player {
        let (tx, rx) = mpsc::channel::<PlayerCommand>();

        let mut sink_handle =
            rodio::DeviceSinkBuilder::open_default_sink().expect("open default audio stream");
        sink_handle.log_on_drop(false);
        let player = rodio::Player::connect_new(&sink_handle.mixer());

        thread::spawn(move || {
            loop {
                match rx.recv() {
                    Ok(cmd) => {
                        match cmd {
                            PlayFile(filename) => match File::open(filename.clone()) {
                                Ok(file) => {
                                    board::write(
                                        &board,
                                        format!("Playing file {}", filename.clone()).as_str(),
                                    );
                                    let buffer = BufReader::new(file);
                                    player.skip_one();
                                    match rodio::Decoder::try_from(buffer) {
                                        Ok(decoder) => {
                                            player.append(decoder);
                                        }
                                        Err(error) => {
                                            board::write_error(
                                                &board,
                                                format!(
                                                    "Error trying to play music file: {}",
                                                    error
                                                )
                                                .as_str(),
                                            );
                                        }
                                    }
                                }
                                Err(error) => {
                                    board::write_error(
                                        &board,
                                        format!("Error while reading file: {}", error).as_str(),
                                    );
                                }
                            },
                            Quit() => {
                                player.stop();
                                break; // no more looping
                            }
                            Stop() => {
                                player.stop();
                            }
                        }
                    }
                    Err(e) => {
                        debug!("Channel to read commands has been closed: {}", e);
                        break;
                    }
                }
            }
            debug!("Stopping player loop");
        });

        Player {
            _sink_handle: sink_handle,
            tx,
        }
    }

    fn send_command(&self, command: PlayerCommand) -> Result<(), String> {
        match self.tx.send(command) {
            Ok(_) => Ok(()),
            Err(error) => Err(error.to_string()),
        }
    }

    pub fn play_file(&self, filename: String) -> Result<(), String> {
        self.send_command(PlayFile(filename))
    }

    pub fn quit(&self) -> Result<(), String> {
        self.send_command(Quit())
    }

    pub fn stop(&self) -> Result<(), String> {
        self.send_command(Stop())
    }
}
