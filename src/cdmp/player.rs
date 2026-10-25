/*
 * Copyright 2026 Edmundo Carmona Antoranz
 * Released under the terms of GPLv3
 *
 * Released as part of cdmp
 */
use rodio::MixerDeviceSink;
use std::fs::File;
use std::io::BufReader;
use std::sync::mpsc;
use std::sync::mpsc::Sender;
use std::thread;

pub struct Player {
    _sink_handle: MixerDeviceSink, // we keep this so that rodio playing does not fall apart
    tx: Sender<String>,
}

impl Player {
    pub fn new() -> Player {
        let (tx, rx) = mpsc::channel::<String>();

        let mut sink_handle =
            rodio::DeviceSinkBuilder::open_default_sink().expect("open default audio stream");
        sink_handle.log_on_drop(false);
        let player = rodio::Player::connect_new(&sink_handle.mixer());

        thread::spawn(move || {
            loop {
                if let Ok(cmd) = rx.recv() {
                    if cmd.starts_with("play ") {
                        let filename = cmd.splitn(2, ' ').nth(1).unwrap();
                        match File::open(filename) {
                            Ok(file) => {
                                let buffer = BufReader::new(file);
                                player.skip_one();
                                player.append(rodio::Decoder::try_from(buffer).unwrap());
                            }
                            Err(error) => {
                                println!("Error while reading file: {}", error);
                            }
                        }
                    } else {
                        eprintln!("Player: Unknown command: {}", cmd);
                    }
                }
            }
        });

        Player {
            _sink_handle: sink_handle,
            tx,
        }
    }

    fn send_message(&self, message: String) -> Result<(), String> {
        let res = match self.tx.send(message) {
            Ok(_) => Ok(()),
            Err(error) => Err(error.to_string()),
        };
        res
    }

    pub fn play_music_file(&mut self, filename: String) -> Result<(), String> {
        self.send_message(format!("play {}", filename))
    }
}
