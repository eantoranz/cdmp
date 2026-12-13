/*
 * Copyright (c) 2026 Edmundo Carmona Antoranz
 * Released under the terms of GPLv3
 *
 * Released as part of cdmp
 */
use lofty::prelude::*;
use lofty::probe::Probe;
use log::{debug, error, trace};
use rodio::source::EmptyCallback;
use rodio::{MixerDeviceSink, Source};
use std::fs::File;
use std::io::BufReader;
use std::sync::{Arc, Mutex};

pub enum PlayerState {
    Playing(String, bool), // specify if we are paused
    Stopped,
}

#[derive(Clone)]
pub struct CdmpTrack {
    pub artist: Option<String>,
    pub title: Option<String>,
    pub album: Option<String>,
    pub filename: String,
}

impl CdmpTrack {
    pub fn new(filename: String) -> Result<Self, String> {
        let f = Probe::open(filename.clone()).or_else(|err| Err(err.to_string()))?;
        let tagged_file = f.read().or_else(|e| Err(e.to_string()))?;
        let (artist, title, album) = match tagged_file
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
                tag.album()
                    .as_deref()
                    .map(|title| Some(title.into()))
                    .flatten(),
            ),
            None => (None, None, None),
        };
        Ok(CdmpTrack {
            artist,
            title,
            album,
            filename,
        })
    }
}

pub struct Player {
    _sink_handle: MixerDeviceSink, // we keep this so that rodio playing does not fall apart
    player: Arc<rodio::Player>,
    playlist: Vec<CdmpTrack>,
    current_playlist_index: usize,

    // FIXME consider changing the following flags for one PlayerState
    stopped: bool,
    paused: bool,

    // pointer/mutex to itself
    itself: Option<Arc<Mutex<Player>>>,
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
            current_playlist_index: 0,
            stopped: true,
            paused: false,
            itself: None,
        }));

        let itself = player.clone();

        player.lock().unwrap().itself = Some(itself);

        player
    }

    fn get_source(&self, filename: String) -> Result<impl Source + Send + 'static, String> {
        let file = File::open(filename.clone()).or_else(|e| Err(e.to_string()))?;
        // rodio decoder
        let reader = BufReader::new(file);
        rodio::Decoder::try_from(reader).or_else(|e| Err(format!("{}", e)))
    }

    pub fn add_to_playlist(&mut self, track: CdmpTrack) {
        let filename = track.filename.clone();
        self.playlist.push(track);
        debug!("Added file {} to playlist", filename);
    }

    pub fn next(&mut self) -> Result<(), String> {
        debug!("Running prev");
        if self.current_playlist_index >= self.playlist.len() - 1 {
            // FIXME support repeat mode (so we go to the beginning)
            return Err("Already at the end of the list".into());
        }
        self.current_playlist_index += 1;
        self.paused = false; // If asking to go to next, we start playing
        self.stopped = false;
        self.player.stop(); // so we clear
        self.play_selected_track()
    }

    pub fn prev(&mut self) -> Result<(), String> {
        debug!("Running prev");
        if self.current_playlist_index == 0 {
            return Err("Already at the top of the list".into());
        }
        self.current_playlist_index -= 1;
        self.paused = false; // If asking to go to prev, we start playing
        self.stopped = false;
        self.player.stop(); // so we clear
        self.play_selected_track()
    }

    /**
     * Start playing selected track (will reset stopped/paused)
     * TODO make it search for the next one if it fails
     */
    fn play_selected_track(&mut self) -> Result<(), String> {
        if self.playlist.is_empty() {
            return Ok(());
        }
        if self.current_playlist_index >= self.playlist.len() {
            self.current_playlist_index = 0;
            // FIXME if repeating, we can continue running so the first track is loaded
            return Ok(());
        }
        let current_track = self.playlist.get(self.current_playlist_index).unwrap();
        let source = self.get_source(current_track.filename.clone())?;
        self.stopped = false;
        self.paused = false;
        // adding real source
        self.player.append(source);
        // and a place to know when the track is finished
        let itself = self.itself.clone().unwrap();
        let callback = EmptyCallback::new(Box::new(move || {
            trace!("Track has finished");
            let mut cdmp_player = itself.lock().unwrap();
            cdmp_player.current_playlist_index += 1;
            trace!("Adding source for the following track");
            // we can still play another track
            cdmp_player
                .play_selected_track()
                .unwrap_or_else(|err| error!("{}", err));
        }));
        self.player.append(callback);
        Ok(())
    }

    pub fn play_pause(&mut self) -> Result<(), String> {
        if self.stopped || self.paused {
            self.play()
        } else {
            Ok(self.pause())
        }
    }

    pub fn play(&mut self) -> Result<(), String> {
        debug!("Running play()");
        // were we playing already?
        if self.stopped {
            trace!("We were stopper so we start playing the selected track");
            self.play_selected_track()
        } else if self.paused {
            // let's just ask to play
            trace!("We were paused so we resume playing");
            self.paused = false;
            Ok(self.player.play())
        } else {
            trace!("We were already playing so nothing to do");
            // nothing to do, we were already playing
            Ok(())
        }
    }

    pub fn stop(&mut self) {
        // stop current track
        if self.paused {
            trace!("We were paused");
            self.paused = false;
        }
        if self.stopped {
            trace!("We were already stopped");
            return;
        }
        debug!("Running stop() on low-level player");
        self.player.stop(); // TODO this clears the sources
        self.stopped = true;
    }

    pub fn pause(&mut self) {
        if self.paused || self.stopped {
            trace!("Not playing right now");
            return;
        }
        debug!("Running pause() on low-level player");
        self.player.pause();
        self.paused = true;
    }

    pub fn clear(&mut self) {
        self.player.stop(); // clears the source
        self.stopped = true;
        self.paused = false;
        self.playlist.clear();
        self.current_playlist_index = 0;
    }

    pub fn get_state(&self) -> PlayerState {
        if self.stopped {
            return PlayerState::Stopped;
        }
        // get current track
        trace!("Active track right now: {}", self.current_playlist_index);
        let track = self.playlist.get(self.current_playlist_index).unwrap(); // FIXME this might break if we are playing the last item from the list and it is deleted

        let pos = self.player.get_pos().as_secs();
        let min = pos / 60;
        let sec = pos % 60;

        let time = format!("{:02}:{:02}", min, sec);

        PlayerState::Playing(
            match (track.artist.clone(), track.title.clone()) {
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
            },
            self.paused,
        )
    }

    pub fn get_playlist(&self) -> Vec<(String, String, String)> {
        let mut res: Vec<(String, String, String)> = vec![];

        for track in self.playlist.iter() {
            res.push((
                track.artist.clone().unwrap_or("Unknown Artist".into()),
                track.title.clone().unwrap_or("Unknown Title".into()),
                track.filename.clone(),
            ));
        }

        res
    }
}
