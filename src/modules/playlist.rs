/*
 * Copyright (c) 2026 Edmundo Carmona Antoranz
 * Released under the terms of GPLv3
 *
 * Released as part of cdmp
 */
use crate::CDMP;
use crate::modules::{Module, ModuleCommand};
use std::rc::Rc;
use std::slice::Iter;

pub struct Playlist {}

impl Playlist {
    pub fn new() -> Rc<Playlist> {
        Rc::new(Playlist {})
    }
}

impl Module for Playlist {
    fn get_name(&self) -> &str {
        "playlist"
    }

    fn get_commands(&self) -> Vec<Rc<dyn ModuleCommand>> {
        vec![Rc::new(Clear {}), Rc::new(List {})]
    }

    fn get_description(&self) -> &str {
        "Module to handle the playlist"
    }

    fn get_children(&self) -> Vec<Rc<dyn Module>> {
        vec![]
    }
}

struct List {}

impl ModuleCommand for List {
    fn get_keyword(&self) -> &str {
        "list"
    }

    fn process_params(&self, cdmp: &mut CDMP, _params: Iter<String>) -> Result<(), String> {
        for track in cdmp.player.lock().unwrap().get_playlist().iter() {
            cdmp.write_on_board(
                format!(
                    "{} - {} ({})",
                    track.0.as_str(),
                    track.1.as_str(),
                    track.2.as_str()
                )
                .as_str(),
            );
        }
        Ok(())
    }

    fn get_help(&self) -> (&str, &str) {
        ("", "List current playlist")
    }
}

struct Clear {}

impl ModuleCommand for Clear {
    fn get_keyword(&self) -> &str {
        "clear"
    }

    fn process_params(&self, cdmp: &mut CDMP, _params: Iter<String>) -> Result<(), String> {
        cdmp.player.lock().unwrap().clear();
        cdmp.write_on_board("List has been cleared");
        Ok(())
    }

    fn get_help(&self) -> (&str, &str) {
        ("", "Clear playlist")
    }
}
