/*
 * Copyright 2026 Edmundo Carmona Antoranz
 * Released under the terms of GPLv3
 *
 * Released as part of cdmp
 */
use crate::player::PlayerCommand::*;
use lofty::prelude::*;
use lofty::probe::Probe;
use log::debug;
use rodio::MixerDeviceSink;
use std::fs::File;
use std::io::BufReader;
use std::path::Path;
use std::sync::mpsc;
use std::sync::mpsc::{Receiver, Sender};
use std::thread;

pub enum PlayerCommand {
    PlayFile(String, Sender<Result<(), String>>),
    Quit(Sender<Result<(), String>>),
    Stop(Sender<Result<(), String>>), // stop playing sounds
    QueryState(Sender<Result<String, String>>),
}

pub struct Player {
    _sink_handle: MixerDeviceSink, // we keep this so that rodio playing does not fall apart
    tx: Sender<PlayerCommand>,
}

fn get_tags(path: &Path) -> Result<(String, String), String> {
    match Probe::open(path) {
        Ok(f) => match f.read() {
            Ok(tagged_file) => match tagged_file
                .primary_tag()
                .or_else(|| tagged_file.first_tag())
            {
                Some(tag) => Ok((
                    tag.artist().as_deref().unwrap_or("Unknown Artist").into(),
                    tag.title().as_deref().unwrap_or("Unknown Title").into(),
                )),
                None => Ok(("Unknown Artist".into(), "Unknown Title".into())),
            },
            Err(e) => Err(e.to_string()),
        },
        Err(e) => Err(e.to_string()),
    }
}

impl Player {
    pub fn new() -> Player {
        let (tx, rx) = mpsc::channel::<PlayerCommand>();

        let mut sink_handle =
            rodio::DeviceSinkBuilder::open_default_sink().expect("open default audio stream");
        sink_handle.log_on_drop(false);
        let player = rodio::Player::connect_new(&sink_handle.mixer());

        thread::spawn(move || {
            let mut state = "Stopped".to_string();
            loop {
                match rx.recv() {
                    Ok(cmd) => {
                        match cmd {
                            PlayFile(filename, reply_to) => match File::open(filename.clone()) {
                                Ok(file) => {
                                    let tags = get_tags(Path::new(&filename));
                                    let buffer = BufReader::new(file);
                                    player.skip_one();
                                    match rodio::Decoder::try_from(buffer) {
                                        Ok(decoder) => {
                                            let what_we_are_playing = match tags {
                                                Ok(tags) => {
                                                    format!(
                                                        "Playing {} - {} ({})",
                                                        tags.0, tags.1, filename
                                                    )
                                                }
                                                Err(_) => {
                                                    format!("Playing {}", filename)
                                                }
                                            };
                                            player.append(decoder);
                                            reply_to.send(Ok(())).unwrap();
                                            state = what_we_are_playing;
                                        }
                                        Err(error) => {
                                            debug!("Error trying to play file: {}", error);
                                            reply_to.send(Err(format!("{}", error))).unwrap();
                                        }
                                    }
                                }
                                Err(error) => {
                                    debug!("Error opening file: {}", error);
                                    reply_to
                                        .send(Err(format!("Error while reading file: {}", error)))
                                        .unwrap();
                                }
                            },
                            Quit(reply_to) => {
                                player.stop();
                                reply_to.send(Ok(())).unwrap();
                                break; // no more looping
                            }
                            Stop(reply_to) => {
                                player.stop();
                                state = "Stopped".into();
                                reply_to.send(Ok(())).unwrap();
                            }
                            QueryState(reply_to) => {
                                if state.starts_with("Playing ") {
                                    let pos = player.get_pos().as_secs();
                                    let min = pos / 60;
                                    let sec = pos % 60;
                                    reply_to
                                        .send(Ok(format!("{} - {:02}:{:02}", state, min, sec)))
                                        .unwrap();
                                } else {
                                    reply_to.send(Ok(state.clone())).unwrap();
                                }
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

    fn send_command(
        &self,
        command: PlayerCommand,
        rx: Receiver<Result<(), String>>,
    ) -> Result<(), String> {
        let res = self.tx.send(command);
        match res {
            Ok(_) => match rx.recv().unwrap() {
                Ok(_) => Ok(()),
                Err(error) => Err(error.to_string()),
            },
            Err(error) => Err(error.to_string()),
        }
    }

    fn send_command_string(
        &self,
        command: PlayerCommand,
        rx: Receiver<Result<String, String>>,
    ) -> Result<String, String> {
        let res = self.tx.send(command);
        match res {
            Ok(_) => match rx.recv().unwrap() {
                Ok(result) => Ok(result),
                Err(error) => Err(error.to_string()),
            },
            Err(error) => Err(error.to_string()),
        }
    }

    pub fn play_file(&self, filename: String) -> Result<(), String> {
        let (tx, rx) = mpsc::channel::<Result<(), String>>();
        self.send_command(PlayFile(filename, tx), rx)
    }

    pub fn quit(&self) -> Result<(), String> {
        let (tx, rx) = mpsc::channel::<Result<(), String>>();
        self.send_command(Quit(tx), rx)
    }

    pub fn stop(&self) -> Result<(), String> {
        let (tx, rx) = mpsc::channel::<Result<(), String>>();
        self.send_command(Stop(tx), rx)
    }

    pub fn query_state(&self) -> Result<String, String> {
        let (tx, rx) = mpsc::channel::<Result<String, String>>();
        self.send_command_string(QueryState(tx), rx)
    }
}
