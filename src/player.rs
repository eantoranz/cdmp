/*
 * Copyright 2026 Edmundo Carmona Antoranz
 * Released under the terms of GPLv3
 *
 * Released as part of cdmp
 */
use crate::player::PlayerCommand::*;
use crate::player::PlayerState::{Playing, Stopped};
use lofty::prelude::*;
use lofty::probe::Probe;
use log::debug;
use rodio::MixerDeviceSink;
use std::fs::File;
use std::io::BufReader;
use std::sync::mpsc;
use std::sync::mpsc::{Receiver, Sender};
use std::thread;

pub enum PlayerState {
    Playing(String),
    Stopped,
}

pub enum PlayerCommand {
    PlayFile(String, Sender<Result<(), String>>),
    Quit(Sender<Result<(), String>>),
    Stop(Sender<Result<(), String>>), // stop playing sounds
    QueryState(Sender<Result<PlayerState, String>>),
}

struct Track {
    artist: Option<String>,
    title: Option<String>,
    path: String,
}

impl Track {
    fn new(path: String) -> Result<(Track, File), String> {
        let file = File::open(path.clone()).or_else(|error| Err(error.to_string()))?;
        let f = Probe::open(path.clone()).unwrap();
        let tagged_file = f.read().or_else(|e| Err(e.to_string()))?;
        let (artist, title) = match tagged_file
            .primary_tag()
            .or_else(|| tagged_file.first_tag())
        {
            Some(tag) => (
                tag.artist()
                    .as_deref()
                    .map(|artist| Some(artist.into()))
                    .flatten(),
                tag.title()
                    .as_deref()
                    .map(|title| Some(title.into()))
                    .flatten(),
            ),
            None => (None, None),
        };
        Ok((
            Track {
                artist,
                title,
                path,
            },
            file,
        ))
    }
}

pub struct Player {
    _sink_handle: MixerDeviceSink, // we keep this so that rodio playing does not fall apart
    tx: Sender<PlayerCommand>,
}

fn get_state(player: &rodio::Player, current_track: &Option<Track>) -> PlayerState {
    current_track
        .as_ref()
        .map(|track| {
            let pos = player.get_pos().as_secs();
            let min = pos / 60;
            let sec = pos % 60;

            let time = format!("{:02}:{:02}", min, sec);

            Playing(match (track.artist.clone(), track.title.clone()) {
                (None, None) => {
                    format!("Playing {} - {}", track.path.as_str(), time)
                }
                (_, _) => {
                    let artist: String = track.artist.clone().unwrap_or("Unknown Artist".into());
                    let title: String = track.title.clone().unwrap_or("Unknown Title".into());
                    format!(
                        "Playing {} - {} ({}) - ({})",
                        artist, title, track.path, time
                    )
                }
            })
        })
        .unwrap_or(Stopped)
}

impl Player {
    pub fn new() -> Player {
        let (tx, rx) = mpsc::channel::<PlayerCommand>();

        let mut sink_handle =
            rodio::DeviceSinkBuilder::open_default_sink().expect("open default audio stream");
        sink_handle.log_on_drop(false);
        let player = rodio::Player::connect_new(&sink_handle.mixer());

        thread::spawn(move || {
            let mut current_track = None;
            loop {
                match rx.recv() {
                    Ok(cmd) => {
                        match cmd {
                            PlayFile(filename, reply_to) => match Track::new(filename) {
                                Ok((track, file)) => {
                                    let buffer = BufReader::new(file);
                                    player.skip_one(); // at the moment we use a single track so this stops playing so what we are playing can be replaced
                                    match rodio::Decoder::try_from(buffer) {
                                        Ok(decoder) => {
                                            player.append(decoder);
                                            reply_to.send(Ok(())).unwrap();
                                            current_track = Some(track);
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
                                current_track = None;
                                player.stop();
                                reply_to.send(Ok(())).unwrap();
                            }
                            QueryState(reply_to) => {
                                reply_to
                                    .send(Ok(get_state(&player, &current_track)))
                                    .unwrap();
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

    fn send_command<MessageType>(
        &self,
        command: PlayerCommand,
        rx: Receiver<Result<MessageType, String>>,
    ) -> Result<MessageType, String> {
        self.tx
            .send(command)
            .or_else(|error| Err(error.to_string()))?;
        rx.recv().unwrap()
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

    pub fn query_state(&self) -> Result<PlayerState, String> {
        let (tx, rx) = mpsc::channel::<Result<PlayerState, String>>();
        self.send_command(QueryState(tx), rx)
    }
}
