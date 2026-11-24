/*
 * Copyright (c) 2026 Edmundo Carmona Antoranz
 * Released under the terms of GPLv3
 *
 * Released as part of cdmp
 */
use crate::player::PlayerState::{Playing, Stopped};
use lofty::prelude::*;
use lofty::probe::Probe;
use log::{debug, trace};
use rodio::{ChannelCount, MixerDeviceSink, SampleRate, Source};
use std::fs::File;
use std::io::BufReader;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub enum PlayerState {
    Playing(String),
    Stopped,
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
    player: Arc<rodio::Player>,
    playlist: Vec<CdmpTrackInfo>,
    track_id_counter: usize,
    current_track: Arc<AtomicUsize>,
}

impl Player {
    pub fn new() -> Arc<Mutex<Player>> {
        let mut sink_handle =
            rodio::DeviceSinkBuilder::open_default_sink().expect("open default audio stream");
        sink_handle.log_on_drop(false);
        let rodio_player = rodio::Player::connect_new(&sink_handle.mixer());

        let player = Arc::new(Mutex::new(Player {
            _sink_handle: sink_handle,
            player: Arc::new(rodio_player),
            playlist: vec![],
            track_id_counter: 0,
            current_track: Arc::new(AtomicUsize::new(0)),
        }));

        player
    }

    fn new_track(
        &self,
        filename: String,
        track_id: usize,
        current_track: Arc<AtomicUsize>,
    ) -> Result<(impl Source + Send + 'static, CdmpTrackInfo), String> {
        match self.get_source(filename.clone(), track_id, current_track) {
            Ok(source) => {
                let track_info = CdmpTrackInfo::new(filename, track_id);

                Ok((source, track_info))
            }
            Err(e) => Err(e.to_string()),
        }
    }

    fn get_source(
        &self,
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
                        let source =
                            CdmpSource::new(rodio_decoder, track_id, current_track.clone());
                        Ok(source)
                    }
                    Err(e) => Err(e.to_string()),
                }
            }
            Err(error) => Err(error.to_string()),
        }
    }

    pub fn add_to_playlist(&mut self, filename: String) -> Result<(), String> {
        self.track_id_counter += 1;
        self.new_track(filename, self.track_id_counter, self.current_track.clone())
            .map(|(source, cdmp_track)| {
                self.playlist.push(cdmp_track);
                self.player.append(source)
            })
        // the player starts playing if it wasn't already
    }

    pub fn next(&self) {
        debug!("Running skip-one on low-level player");
        self.player.skip_one()
    }

    pub fn prev(&self) {
        debug!("Running prev (which does not exist in low-level player)");
        // rodio does not provide a mechanism to go back so let's clear and insert the tracks from the previous one
        let is_paused = self.player.is_paused();
        let current_track_id = self.current_track.load(Ordering::Acquire);
        if current_track_id != 0 {
            // some track is currently been played... let's find its index
            let mut i: usize = 0;
            let mut found = false;
            while i < self.playlist.len() {
                if self.playlist[i].track_id == current_track_id {
                    found = true;
                    break;
                }
                i += 1;
            }
            if found && i > 0 {
                // found the track
                self.player.clear();
                // we need to create the sources from the files again
                let mut started = false;
                for track in self.playlist[i - 1..].iter() {
                    match self.get_source(
                        track.filename.clone(),
                        track.track_id,
                        self.current_track.clone(),
                    ) {
                        Ok(source) => {
                            self.player.append(source);
                            if !started && !is_paused {
                                self.player.play();
                                started = true;
                            }
                        }
                        Err(error) => {
                            debug!("Error placing source on the player: {}", error);
                        }
                    }
                }
            }
        }
    }

    pub fn play(&self) {
        debug!("Running play() on low-level player");
        self.player.play()
    }

    pub fn stop(&self) {
        debug!("Running stop() on low-level player");
        self.player.stop()
    }

    pub fn pause(&self) {
        debug!("Running pause() on low-level player");
        self.player.pause()
    }

    pub fn get_state(&self) -> PlayerState {
        // get current track
        let active_id = self.current_track.load(Ordering::Acquire);
        trace!("Active track right now: {}", active_id);
        let current_track = self
            .playlist
            .iter()
            .find(|track| track.track_id == active_id);

        current_track
            .as_ref()
            .map(|track| {
                let pos = self.player.get_pos().as_secs();
                let min = pos / 60;
                let sec = pos % 60;

                let time = format!("{:02}:{:02}", min, sec);

                Playing(match (track.artist.clone(), track.title.clone()) {
                    (None, None) => {
                        format!("Playing {} - {}", track.filename.as_str(), time)
                    }
                    (_, _) => {
                        let artist: String =
                            track.artist.clone().unwrap_or("Unknown Artist".into());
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
}
