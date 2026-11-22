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
use rodio::{ChannelCount, MixerDeviceSink, SampleRate, Source};
use std::fs::File;
use std::io::BufReader;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, Sender};
use std::sync::{Arc, mpsc};
use std::thread;
use std::time::Duration;

pub enum PlayerState {
    Playing(String),
    Stopped,
}

pub enum PlayerCommand {
    AddFileToPlaylist(String, Sender<Result<(), String>>),
    Next(Sender<Result<(), String>>),
    Play(Sender<Result<(), String>>), // start/resume playing
    Pause(Sender<Result<(), String>>),
    Prev(Sender<Result<(), String>>),
    QueryState(Sender<Result<PlayerState, String>>),
    Quit(Sender<Result<(), String>>),
    Stop(Sender<Result<(), String>>), // stop playing sounds
}

struct CdmpTrackInfo {
    artist: Option<String>,
    title: Option<String>,
    filename: String,
    track_id: usize,
}

impl CdmpTrackInfo {
    fn new(filename: String, track_id: usize) -> Self {
        let f = Probe::open(filename.clone()).unwrap();
        let tagged_file = f.read().ok();
        let (artist, title) = match tagged_file {
            Some(tagged_file) => match tagged_file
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
            },
            None => (None, None),
        };
        CdmpTrackInfo {
            artist,
            title,
            filename,
            track_id,
        }
    }
}

struct CdmpSource<S: Source> {
    // rodio playlist stuff is following
    inner: S,
    track_id: usize,
    current_track: Arc<AtomicUsize>,
    started: bool,
}

impl<S: Source> CdmpSource<S> {
    fn new(rodio_decoder: S, track_id: usize, current_track: Arc<AtomicUsize>) -> Self {
        CdmpSource {
            inner: rodio_decoder,
            track_id,
            current_track,
            started: false,
        }
    }
}

impl<S: Source> Iterator for CdmpSource<S> {
    type Item = S::Item;

    fn next(&mut self) -> Option<Self::Item> {
        if !self.started {
            self.started = true;
            self.current_track.store(self.track_id, Ordering::Release);
        }

        self.inner.next().or_else(|| {
            self.current_track
                .compare_exchange(self.track_id, 0, Ordering::AcqRel, Ordering::Acquire)
                .unwrap();
            None
        })
    }
}

impl<S: Source> Source for CdmpSource<S> {
    fn current_span_len(&self) -> Option<usize> {
        self.inner.current_span_len()
    }

    fn channels(&self) -> ChannelCount {
        self.inner.channels()
    }

    fn sample_rate(&self) -> SampleRate {
        self.inner.sample_rate()
    }

    fn total_duration(&self) -> Option<Duration> {
        self.inner.total_duration()
    }
}

pub struct Player {
    _sink_handle: MixerDeviceSink, // we keep this so that rodio playing does not fall apart
    tx: Sender<PlayerCommand>,
}

fn get_state(player: &rodio::Player, current_track: Option<&CdmpTrackInfo>) -> PlayerState {
    current_track
        .as_ref()
        .map(|track| {
            let pos = player.get_pos().as_secs();
            let min = pos / 60;
            let sec = pos % 60;

            let time = format!("{:02}:{:02}", min, sec);

            Playing(match (track.artist.clone(), track.title.clone()) {
                (None, None) => {
                    format!("Playing {} - {}", track.filename.as_str(), time)
                }
                (_, _) => {
                    let artist: String = track.artist.clone().unwrap_or("Unknown Artist".into());
                    let title: String = track.title.clone().unwrap_or("Unknown Title".into());
                    format!(
                        "Playing {} - {} ({}) - ({})",
                        artist, title, track.filename, time
                    )
                }
            })
        })
        .unwrap_or(Stopped)
}

fn new_track(
    filename: String,
    track_id: usize,
    current_track: Arc<AtomicUsize>,
) -> Result<(impl Source + Send + 'static, CdmpTrackInfo), String> {
    match get_source(filename.clone(), track_id, current_track) {
        Ok(source) => {
            let track_info = CdmpTrackInfo::new(filename, track_id);

            Ok((source, track_info))
        }
        Err(e) => Err(e.to_string()),
    }
}

fn get_source(
    filename: String,
    track_id: usize,
    current_track: Arc<AtomicUsize>,
) -> Result<impl Source + Send + 'static, String> {
    match File::open(filename.clone()) {
        Ok(file) => {
            // rodio decoder
            let reader = BufReader::new(file);
            match rodio::Decoder::try_from(reader) {
                Ok(rodio_decoder) => {
                    let source = CdmpSource::new(rodio_decoder, track_id, current_track.clone());
                    Ok(source)
                }
                Err(e) => Err(e.to_string()),
            }
        }
        Err(error) => Err(error.to_string()),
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
            let mut track_id_counter: usize = 0;
            let current_track = Arc::new(AtomicUsize::new(0));
            let mut playlist: Vec<CdmpTrackInfo> = vec![]; // our playlist
            loop {
                match rx.recv() {
                    Ok(cmd) => {
                        match cmd {
                            AddFileToPlaylist(filename, reply_to) => {
                                track_id_counter += 1;
                                match new_track(filename, track_id_counter, current_track.clone()) {
                                    Ok((source, cdmp_track)) => {
                                        playlist.push(cdmp_track);
                                        player.append(source);

                                        reply_to.send(Ok(())).unwrap();
                                    }
                                    Err(error) => reply_to.send(Err(error.to_string())).unwrap(),
                                };
                            }
                            Next(reply_to) => {
                                player.skip_one();
                                reply_to.send(Ok(())).unwrap();
                            }
                            Prev(reply_to) => {
                                // rodio does not provide a mechanism to go back so let's clear and insert the tracks from the previous one
                                let is_paused = player.is_paused();
                                let current_track_id = current_track.load(Ordering::Acquire);
                                if current_track_id != 0 {
                                    // some track is currently been played... let's find its index
                                    let mut i: usize = 0;
                                    let mut found = false;
                                    while i < playlist.len() {
                                        if playlist[i].track_id == current_track_id {
                                            found = true;
                                            break;
                                        }
                                        i += 1;
                                    }
                                    if found && i > 0 {
                                        // found the track
                                        player.clear();
                                        // we need to create the sources from the files again
                                        let mut started = false;
                                        for track in playlist[i - 1..].iter() {
                                            match get_source(
                                                track.filename.clone(),
                                                track.track_id,
                                                current_track.clone(),
                                            ) {
                                                Ok(source) => {
                                                    player.append(source);
                                                    if !started && !is_paused {
                                                        player.play();
                                                        started = true;
                                                    }
                                                }
                                                Err(error) => {
                                                    debug!(
                                                        "Error placing source on the player: {}",
                                                        error
                                                    );
                                                }
                                            }
                                        }
                                    }
                                }
                                reply_to.send(Ok(())).unwrap();
                            }
                            Play(reply_to) => {
                                player.play();
                                reply_to.send(Ok(())).unwrap();
                            }
                            Pause(reply_to) => {
                                player.pause();
                                reply_to.send(Ok(())).unwrap();
                            }
                            QueryState(reply_to) => {
                                // get current track
                                let active_id = current_track.load(Ordering::Acquire);
                                debug!("Active track right now: {}", active_id);
                                reply_to
                                    .send(Ok(get_state(
                                        &player,
                                        playlist
                                            .iter()
                                            .filter(|track| track.track_id == active_id)
                                            .next(),
                                    )))
                                    .unwrap();
                            }
                            Quit(reply_to) => {
                                player.stop();
                                reply_to.send(Ok(())).unwrap();
                                break; // no more looping
                            }
                            Stop(reply_to) => {
                                player.stop();
                                reply_to.send(Ok(())).unwrap();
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

    pub fn add_file(&self, filename: String) -> Result<(), String> {
        let (tx, rx) = mpsc::channel::<Result<(), String>>();
        self.send_command(AddFileToPlaylist(filename, tx), rx)
    }

    pub fn play(&self) -> Result<(), String> {
        let (tx, rx) = mpsc::channel::<Result<(), String>>();
        self.send_command(Play(tx), rx)
    }

    pub fn pause(&self) -> Result<(), String> {
        let (tx, rx) = mpsc::channel::<Result<(), String>>();
        self.send_command(Pause(tx), rx)
    }

    pub fn next(&self) -> Result<(), String> {
        let (tx, rx) = mpsc::channel::<Result<(), String>>();
        self.send_command(Next(tx), rx)
    }

    pub fn prev(&self) -> Result<(), String> {
        let (tx, rx) = mpsc::channel::<Result<(), String>>();
        self.send_command(Prev(tx), rx)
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
