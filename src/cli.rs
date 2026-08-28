use std::{
    error::Error,
    fmt,
    io::{self, IsTerminal},
};

use chrono::{Local, NaiveDate};
use clap::{Args, Parser, Subcommand, ValueEnum};
use terminal_size::{Width, terminal_size_of};

use crate::{
    calendar::{BsMonth, MonthView},
    date,
    interactive::{self, Options as InteractiveOptions},
    presentation::BsDigits,
    render::{self, RenderOptions},
    status::{self, StatusFormat},
};

const DEFAULT_TERMINAL_WIDTH: usize = 80;
const MINIMUM_COMPACT_WIDTH: usize = 45;
const MINIMUM_WIDE_WIDTH: usize = 71;

#[derive(Debug, Parser)]
#[command(
    name = "patro",
    version,
    about = "A dual Bikram Sambat and Gregorian calendar for Unix terminals and status bars.",
    long_about = None
)]
pub(crate) struct Cli {
    /// Control terminal styling. `auto` enables it only for an interactive stdout.
    #[arg(long, value_enum, global = true, default_value_t = ColorMode::Auto)]
    color: ColorMode,
    /// Select the numeral system used for Bikram Sambat values.
    #[arg(long, value_enum, global = true, default_value_t = DigitMode::Devanagari)]
    digits: DigitMode,
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Clone, Copy, Debug, ValueEnum)]
enum ColorMode {
    /// Use styling only when stdout is interactive and `NO_COLOR` is unset.
    Auto,
    /// Always emit ANSI styling, including when output is redirected.
    Always,
    /// Never emit ANSI styling.
    Never,
}

#[derive(Clone, Copy, Debug, ValueEnum)]
enum DigitMode {
    /// Use Devanagari numerals for Bikram Sambat values.
    Devanagari,
    /// Use Latin numerals while retaining Nepali month names.
    Latin,
}

#[derive(Clone, Copy, Debug, ValueEnum)]
enum StatusOutput {
    /// Emit one plain text line for shell-friendly status bars.
    Text,
    /// Emit one compact JSON object for a Waybar custom module.
    Waybar,
}

impl From<DigitMode> for BsDigits {
    fn from(mode: DigitMode) -> Self {
        match mode {
            DigitMode::Devanagari => Self::Devanagari,
            DigitMode::Latin => Self::Latin,
        }
    }
}

impl From<StatusOutput> for StatusFormat {
    fn from(output: StatusOutput) -> Self {
        match output {
            StatusOutput::Text => Self::Text,
            StatusOutput::Waybar => Self::Waybar,
        }
    }
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Show today's Bikram Sambat and Gregorian dates.
    Today {
        /// Render a specific Gregorian date instead of the local date.
        #[arg(long, value_name = "YYYY-MM-DD")]
        date: Option<String>,
    },
    /// Render a Bikram Sambat month with its paired Gregorian dates.
    Cal(CalendarArguments),
    /// Show a compact dual-date status payload.
    Status {
        /// Choose the protocol required by the status-bar consumer.
        #[arg(long, value_enum, default_value_t = StatusOutput::Text)]
        output: StatusOutput,
    },
}

#[derive(Args, Debug)]
struct CalendarArguments {
    /// Bikram Sambat year. Provide this together with `BS_MONTH`.
    #[arg(value_name = "BS_YEAR")]
    year: Option<i32>,
    /// Bikram Sambat month from 1 (Baisakh) through 12 (Chaitra).
    #[arg(value_name = "BS_MONTH")]
    month: Option<u8>,
    /// Use shorter Gregorian day labels in each calendar cell.
    #[arg(long)]
    compact: bool,
    /// Browse months with keyboard navigation in an alternate terminal screen.
    #[arg(long)]
    interactive: bool,
    /// Assume this terminal width instead of detecting it.
    #[arg(long, value_name = "COLUMNS")]
    width: Option<u16>,
    /// Mark this Gregorian date as today instead of the local date.
    #[arg(long, value_name = "YYYY-MM-DD")]
    today: Option<String>,
}

impl CalendarArguments {
    const fn current() -> Self {
        Self {
            year: None,
            month: None,
            compact: false,
            interactive: false,
            width: None,
            today: None,
        }
    }
}

#[derive(Debug)]
pub(crate) enum CliError {
    Date(date::DateError),
    IncompleteCalendarMonth,
    TerminalTooNarrow { width: usize },
    InteractiveRequiresTerminal,
    InteractiveWidthUnsupported,
    Interactive(io::Error),
}

impl fmt::Display for CliError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Date(error) => error.fmt(formatter),
            Self::IncompleteCalendarMonth => {
                write!(formatter, "provide both BS_YEAR and BS_MONTH, or neither")
            }
            Self::TerminalTooNarrow { width } => write!(
                formatter,
                "terminal width {width} is too narrow for a calendar; Patro requires at least {MINIMUM_COMPACT_WIDTH} columns"
            ),
            Self::InteractiveRequiresTerminal => write!(
                formatter,
                "--interactive requires both stdin and stdout to be terminals"
            ),
            Self::InteractiveWidthUnsupported => write!(
                formatter,
                "--width cannot be used with --interactive; resize the terminal instead"
            ),
            Self::Interactive(error) => write!(formatter, "interactive terminal error: {error}"),
        }
    }
}

impl Error for CliError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Date(error) => Some(error),
            Self::Interactive(error) => Some(error),
            Self::IncompleteCalendarMonth
            | Self::TerminalTooNarrow { .. }
            | Self::InteractiveRequiresTerminal
            | Self::InteractiveWidthUnsupported => None,
        }
    }
}

impl From<date::DateError> for CliError {
    fn from(error: date::DateError) -> Self {
        Self::Date(error)
    }
}

pub(crate) fn run() -> Result<(), CliError> {
    let cli = Cli::parse();
    let color_enabled = color_enabled(cli.color);
    let digits = cli.digits.into();

    match cli.command {
        Some(Command::Today { date }) => show_today(date.as_deref(), color_enabled, digits),
        Some(Command::Cal(arguments)) => show_calendar(&arguments, color_enabled, digits),
        Some(Command::Status { output }) => show_status(output.into(), digits),
        None => show_calendar(&CalendarArguments::current(), color_enabled, digits),
    }
}

fn show_today(
    requested_date: Option<&str>,
    color_enabled: bool,
    digits: BsDigits,
) -> Result<(), CliError> {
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

    print!(
        "{}",
        render::today(today_cell, RenderOptions::new(false, color_enabled, digits))
    );
    Ok(())
}

fn show_calendar(
    arguments: &CalendarArguments,
    color_enabled: bool,
    digits: BsDigits,
) -> Result<(), CliError> {
    let request = calendar_request(arguments)?;

    if arguments.interactive {
        if arguments.width.is_some() {
            return Err(CliError::InteractiveWidthUnsupported);
        }
        if !interactive::terminals_available() {
            return Err(CliError::InteractiveRequiresTerminal);
        }

        let home = month_for_date(request.today)?;
        return interactive::run(InteractiveOptions {
            selected: request.selected,
            home,
            today: request.today,
            compact: request.compact,
            color_enabled,
            digits,
        })
        .map_err(CliError::Interactive);
    }

    let month_view = MonthView::new(
        request.selected.year(),
        request.selected.month(),
        request.today,
    )?;
    let columns = terminal_columns(arguments.width);
    let compact = compact_for_width(columns, request.compact)?;

    print!(
        "{}",
        render::month(
            &month_view,
            RenderOptions::for_calendar(compact, color_enabled, digits, columns)
        )
    );
    Ok(())
}

#[derive(Clone, Copy)]
struct CalendarRequest {
    selected: BsMonth,
    today: NaiveDate,
    compact: bool,
}

fn calendar_request(arguments: &CalendarArguments) -> Result<CalendarRequest, CliError> {
    let today = arguments
        .today
        .as_deref()
        .map_or_else(|| Ok(local_today()), parse_date)?;
    let selected = match (arguments.year, arguments.month) {
        (Some(year), Some(month)) => BsMonth::new(year, month)?,
        (None, None) => month_for_date(today)?,
        _ => return Err(CliError::IncompleteCalendarMonth),
    };

    Ok(CalendarRequest {
        selected,
        today,
        compact: arguments.compact,
    })
}

fn month_for_date(date: NaiveDate) -> Result<BsMonth, CliError> {
    let bs_date = date::ad_to_bs(date)?;
    Ok(BsMonth::new(bs_date.year(), bs_date.month())?)
}

fn show_status(output: StatusFormat, digits: BsDigits) -> Result<(), CliError> {
    let ad_date = local_today();
    let bs_date = date::ad_to_bs(ad_date)?;

    print!("{}", status::render(ad_date, bs_date, output, digits));
    Ok(())
}

fn local_today() -> NaiveDate {
    Local::now().date_naive()
}

fn parse_date(value: &str) -> Result<NaiveDate, date::DateError> {
    NaiveDate::parse_from_str(value, "%Y-%m-%d")
        .map_err(|_| date::DateError::InvalidGregorianInput(value.to_owned()))
}

fn terminal_columns(requested_width: Option<u16>) -> usize {
    requested_width.map_or_else(
        || {
            if io::stdout().is_terminal() {
                terminal_size_of(io::stdout())
                    .map_or(DEFAULT_TERMINAL_WIDTH, |(Width(width), _)| {
                        usize::from(width)
                    })
            } else {
                DEFAULT_TERMINAL_WIDTH
            }
        },
        usize::from,
    )
}

fn compact_for_width(width: usize, explicitly_compact: bool) -> Result<bool, CliError> {
    if width < MINIMUM_COMPACT_WIDTH {
        return Err(CliError::TerminalTooNarrow { width });
    }

    Ok(explicitly_compact || width < MINIMUM_WIDE_WIDTH)
}

fn color_enabled(mode: ColorMode) -> bool {
    color_enabled_for(
        mode,
        io::stdout().is_terminal(),
        std::env::var_os("NO_COLOR").is_some(),
    )
}

const fn color_enabled_for(
    mode: ColorMode,
    stdout_is_terminal: bool,
    no_color_is_set: bool,
) -> bool {
    match mode {
        ColorMode::Auto => stdout_is_terminal && !no_color_is_set,
        ColorMode::Always => true,
        ColorMode::Never => false,
    }
}

#[cfg(test)]
mod tests {
    use super::{ColorMode, color_enabled_for, compact_for_width};

    #[test]
    fn automatic_color_respects_interactivity_and_no_color() {
        assert!(color_enabled_for(ColorMode::Auto, true, false));
        assert!(!color_enabled_for(ColorMode::Auto, false, false));
        assert!(!color_enabled_for(ColorMode::Auto, true, true));
        assert!(color_enabled_for(ColorMode::Always, false, true));
        assert!(!color_enabled_for(ColorMode::Never, true, false));
    }

    #[test]
    fn layout_selection_is_deterministic_at_each_width_boundary() {
        assert!(!compact_for_width(71, false).expect("width is supported"));
        assert!(compact_for_width(70, false).expect("width is supported"));
        assert!(compact_for_width(80, true).expect("width is supported"));
        assert!(compact_for_width(44, true).is_err());
    }
}
