/*
 * Copyright 2026 Edmundo Carmona Antoranz
 * Released under the terms of GPLv3
 *
 * Released as part of cdmp
 */

use clap::Parser;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(author, version, about = "CDMP arguments")]
pub struct Args {
    //#[arg(required = false, help = "Blah file to play.")]
    #[arg(required = false, help = "File to play.")]
    pub file: Option<PathBuf>,
}
