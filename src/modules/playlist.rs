/*
 * Copyright (c) 2026 Edmundo Carmona Antoranz
 * Released under the terms of GPLv3
 *
 * Released as part of cdmp
 */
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
        vec![]
    }

    fn get_description(&self) -> &str {
        "Module to handle the playlist"
    }

    fn get_children(&self) -> Vec<Rc<dyn Module>> {
        vec![]
    }
}
