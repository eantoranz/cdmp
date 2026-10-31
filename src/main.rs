/*
 * Copyright 2026 Edmundo Carmona Antoranz
 * Released under the terms of GPLv3
 *
 * Released as part of cdmp
 */
use crate::cdmp::run_cdmp;
use env_logger::Env;

mod cdmp;

fn main() {
    env_logger::Builder::from_env(Env::default()).init();
    run_cdmp();
}
