use chrono::{Local, NaiveDate};
use clap::{Parser, Subcommand};

use crate::{calendar::MonthView, date, render};

#[derive(Debug, Parser)]
#[command(
    name = "patro",
    version,
    about = "A dual Bikram Sambat and Gregorian calendar for Unix terminals and status bars.",
    long_about = None
)]
pub(crate) struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Show today's Bikram Sambat and Gregorian dates.
    Today {
        /// Render a specific Gregorian date instead of the local date.
        #[arg(long, value_name = "YYYY-MM-DD")]
        date: Option<String>,
    },
}

pub(crate) fn run() -> Result<(), date::DateError> {
    let cli = Cli::parse();

    match cli.command.unwrap_or(Command::Today { date: None }) {
        Command::Today { date } => show_today(date.as_deref()),
    }
}

fn show_today(requested_date: Option<&str>) -> Result<(), date::DateError> {
    let ad_date = match requested_date {
        Some(value) => parse_date(value)?,
        None => local_today(),
    };
    let bs_date = date::ad_to_bs(ad_date)?;
    let month_view = MonthView::new(bs_date.year(), bs_date.month(), ad_date)?;
    let today_cell = month_view
        .today()
        .expect("the converted local date belongs to its generated BS month");

    debug_assert_eq!(date::bs_to_ad(bs_date), ad_date);

    print!("{}", render::today(today_cell));
    Ok(())
}

fn local_today() -> NaiveDate {
    Local::now().date_naive()
}

fn parse_date(value: &str) -> Result<NaiveDate, date::DateError> {
    NaiveDate::parse_from_str(value, "%Y-%m-%d")
        .map_err(|_| date::DateError::InvalidGregorianInput(value.to_owned()))
}
