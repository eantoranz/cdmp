/*
 * Copyright (c) 2026 Edmundo Carmona Antoranz
 * Released under the terms of GPLv3
 *
 * Released as part of cdmp
 */
use crate::CdmpCommand;
use crate::CdmpCommand::{PlaylistClear, PlaylistList};
use crate::modules::{Module, ModuleCommand};
use std::rc::Rc;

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

    fn process_params(&self, _params: Vec<String>) -> Result<CdmpCommand, String> {
        Ok(PlaylistList())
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

    fn process_params(&self, _params: Vec<String>) -> Result<CdmpCommand, String> {
        Ok(PlaylistClear())
    }

    fn get_help(&self) -> (&str, &str) {
        ("", "Clear playlist")
    }
}
