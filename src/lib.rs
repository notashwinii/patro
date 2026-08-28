//! Internal application modules for the Patro command-line interface.

use std::process::ExitCode;

mod calendar;
mod cli;
mod date;
mod interactive;
mod presentation;
mod render;
mod status;

/// Runs the command-line interface.
#[must_use]
pub fn run() -> ExitCode {
    match cli::run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("patro: {error}");
            ExitCode::FAILURE
        }
    }
}
