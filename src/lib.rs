//! Internal application modules for the Patro command-line interface.

mod calendar;
mod cli;
mod date;
mod render;
mod status;

/// Runs the command-line interface.
pub fn run() {
    cli::parse();
}
