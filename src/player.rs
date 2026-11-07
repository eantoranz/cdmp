/*
 * Copyright 2026 Edmundo Carmona Antoranz
 * Released under the terms of GPLv3
 *
 * Released as part of cdmp
 */
use crate::player::PlayerCommand::*;
use log::{debug, info};
use rodio::MixerDeviceSink;
use std::fs::File;
use std::io::BufReader;
use std::sync::mpsc;
use std::sync::mpsc::Sender;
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
    pub fn new() -> Player {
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
                                    info!("Playing file {}", filename.clone());
                                    let buffer = BufReader::new(file);
                                    player.skip_one();
                                    player.append(rodio::Decoder::try_from(buffer).unwrap());
                                }
                                Err(error) => {
                                    println!("Error while reading file: {}", error);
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
            debug!("Stopping player");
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
