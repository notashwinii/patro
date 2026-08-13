use clap::Parser;

#[derive(Debug, Parser)]
#[command(
    name = "patro",
    version,
    about = "A dual Bikram Sambat and Gregorian calendar for Unix terminals and status bars.",
    long_about = None
)]
pub(crate) struct Cli;

pub(crate) fn parse() {
    Cli::parse();
}
