/*
 * Copyright (c) 2026 Edmundo Carmona Antoranz
 * Released under the terms of GPLv3
 *
 * Released as part of cdmp
 */
pub mod config;
mod playlist;
pub mod root;

use crate::CDMP;
use std::rc::Rc;
use std::slice::Iter;

pub trait ModuleCommand {
    fn get_keyword(&self) -> &str;

    fn process_params(&self, cdmp: &mut CDMP, params: Iter<String>) -> Result<(), String>;

    /**
     * (Params/options/etc, help message)
     */
    fn get_help(&self) -> (&str, &str);
}

pub trait Module {
    fn get_name(&self) -> &str;

    fn get_commands(&self) -> Vec<Rc<dyn ModuleCommand>>;

    fn get_description(&self) -> &str;

    fn get_children(&self) -> Vec<Rc<dyn Module>>;
}
