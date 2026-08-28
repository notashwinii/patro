//! Terminal layout and semantic style rendering.

use chrono::Datelike;
use unicode_width::UnicodeWidthStr;

use crate::{
    calendar::{CalendarCell, MonthView},
    date,
    presentation::{self, BsDigits},
};

const WEEK_LENGTH: usize = 7;
const CELL_WIDTH: usize = 9;
const MINIMUM_COMPACT_CELL_WIDTH: usize = 5;
const CALENDAR_INDENT: usize = 2;
const COLUMN_GAP_WIDTH: usize = 1;

const WEEKDAY_HEADINGS: [&str; WEEK_LENGTH] = ["SUN", "MON", "TUE", "WED", "THU", "FRI", "SAT"];

/// Output choices resolved by the command layer before rendering begins.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct RenderOptions {
    compact: bool,
    color_enabled: bool,
    bs_digits: BsDigits,
    cell_width: usize,
}

impl RenderOptions {
    pub(crate) const fn new(compact: bool, color_enabled: bool, bs_digits: BsDigits) -> Self {
        Self {
            compact,
            color_enabled,
            bs_digits,
            cell_width: CELL_WIDTH,
        }
    }

    /// Builds calendar options that fit within the requested terminal width.
    pub(crate) const fn for_calendar(
        compact: bool,
        color_enabled: bool,
        bs_digits: BsDigits,
        terminal_width: usize,
    ) -> Self {
        let cell_width = if compact {
            compact_cell_width(terminal_width)
        } else {
            CELL_WIDTH
        };

        Self {
            compact,
            color_enabled,
            bs_digits,
            cell_width,
        }
    }
}

#[derive(Clone, Copy)]
enum TextStyle {
    Title,
    Secondary,
    Weekday,
    BsDate,
    AdDate,
    Today,
    Divider,
}

/// Renders one readable, dual-calendar date summary without terminal styling.
pub(crate) fn today(cell: &CalendarCell, options: RenderOptions) -> String {
    let bs_month_ne = date::month_name_ne(cell.bs_date.month()).expect("BsDate month is valid");
    let bs_month_en = date::month_name_en(cell.bs_date.month()).expect("BsDate month is valid");
    let weekday = presentation::weekday_name(cell.ad_date.weekday());
    let ad_month = presentation::gregorian_month_name(cell.ad_date.month());

    let bs_line = format!(
        "{bs_month_ne} {}, {}",
        presentation::bs_numeral(i32::from(cell.bs_date.day()), options.bs_digits),
        presentation::bs_numeral(cell.bs_date.year(), options.bs_digits),
    );
    let ad_line = format!(
        "{bs_month_en} {}, {} · {weekday}, {} {ad_month} {}",
        cell.bs_date.day(),
        cell.bs_date.year(),
        cell.ad_date.day(),
        cell.ad_date.year(),
    );

    format!(
        "  {}\n  {}\n",
        style(&bs_line, TextStyle::Title, options.color_enabled),
        style(&ad_line, TextStyle::Secondary, options.color_enabled),
    )
}

/// Renders an ANSI-free dual-calendar month in wide or compact form.
pub(crate) fn month(view: &MonthView, options: RenderOptions) -> String {
    let bs_month_ne = date::month_name_ne(view.bs_month).expect("MonthView month is valid");
    let bs_month_en = date::month_name_en(view.bs_month).expect("MonthView month is valid");
    let title = format!(
        "{bs_month_ne} {} · {bs_month_en} {}",
        presentation::bs_numeral(view.bs_year, options.bs_digits),
        view.bs_year,
    );
    let secondary = gregorian_range(view.ad_start, view.ad_end);
    let mut rendered = format!(
        "  {}\n  {}\n\n",
        style(&title, TextStyle::Title, options.color_enabled),
        style(&secondary, TextStyle::Secondary, options.color_enabled),
    );

    rendered.push_str("  ");
    rendered.push_str(&style(
        &week_heading_line(options.cell_width),
        TextStyle::Weekday,
        options.color_enabled,
    ));
    rendered.push('\n');
    rendered.push_str("  ");
    rendered.push_str(&style(
        &"─".repeat(calendar_width(options.cell_width)),
        TextStyle::Divider,
        options.color_enabled,
    ));
    rendered.push('\n');

    for week in &view.weeks {
        rendered.push_str(&week_line(
            week,
            options.cell_width,
            options.color_enabled,
            |cell| {
                let day =
                    presentation::bs_numeral(i32::from(cell.bs_date.day()), options.bs_digits);
                if cell.is_today {
                    (format!("●{day}"), TextStyle::Today)
                } else {
                    (day, TextStyle::BsDate)
                }
            },
        ));
        rendered.push_str(&week_line(
            week,
            options.cell_width,
            options.color_enabled,
            |cell| {
                let label = if options.compact {
                    cell.ad_date.day().to_string()
                } else {
                    let month = presentation::gregorian_month_abbreviation(cell.ad_date.month());
                    format!("{month} {}", cell.ad_date.day())
                };
                (label, TextStyle::AdDate)
            },
        ));
    }

    rendered
}

fn gregorian_range(start: chrono::NaiveDate, end: chrono::NaiveDate) -> String {
    let start_month = presentation::gregorian_month_abbreviation(start.month());
    let end_month = presentation::gregorian_month_abbreviation(end.month());

    if start.year() == end.year() {
        if start.month() == end.month() {
            format!(
                "{start_month} {}–{}, {}",
                start.day(),
                end.day(),
                start.year()
            )
        } else {
            format!(
                "{start_month} {}–{end_month} {}, {}",
                start.day(),
                end.day(),
                start.year()
            )
        }
    } else {
        format!(
            "{start_month} {}, {}–{end_month} {}, {}",
            start.day(),
            start.year(),
            end.day(),
            end.year()
        )
    }
}

fn week_heading_line(cell_width: usize) -> String {
    let headings = WEEKDAY_HEADINGS.map(|heading| center(heading, cell_width));
    headings.join(" ")
}

fn week_line(
    week: &[Option<CalendarCell>; 7],
    cell_width: usize,
    color_enabled: bool,
    format_cell: impl Fn(&CalendarCell) -> (String, TextStyle),
) -> String {
    let cells = week.map(|cell| {
        cell.map_or_else(
            || " ".repeat(cell_width),
            |cell| {
                let (label, text_style) = format_cell(&cell);
                style(&center(&label, cell_width), text_style, color_enabled)
            },
        )
    });
    format!("  {}\n", cells.join(" "))
}

fn center(value: &str, cell_width: usize) -> String {
    let display_width = UnicodeWidthStr::width(value);
    let remaining_width = cell_width
        .checked_sub(display_width)
        .expect("calendar cell labels fit their display width");
    let leading = remaining_width / 2;
    let trailing = remaining_width - leading;

    format!("{}{}{}", " ".repeat(leading), value, " ".repeat(trailing))
}

const fn calendar_width(cell_width: usize) -> usize {
    cell_width * WEEK_LENGTH + COLUMN_GAP_WIDTH * (WEEK_LENGTH - 1)
}

const fn compact_cell_width(terminal_width: usize) -> usize {
    let available_width =
        terminal_width.saturating_sub(CALENDAR_INDENT + COLUMN_GAP_WIDTH * (WEEK_LENGTH - 1));
    let cell_width = available_width / WEEK_LENGTH;

    if cell_width < MINIMUM_COMPACT_CELL_WIDTH {
        MINIMUM_COMPACT_CELL_WIDTH
    } else if cell_width > CELL_WIDTH {
        CELL_WIDTH
    } else {
        cell_width
    }
}

fn style(value: &str, text_style: TextStyle, color_enabled: bool) -> String {
    if !color_enabled {
        return value.to_owned();
    }

    let ansi = match text_style {
        TextStyle::Title | TextStyle::Weekday | TextStyle::BsDate => "\u{1b}[1m",
        TextStyle::Secondary | TextStyle::AdDate | TextStyle::Divider => "\u{1b}[2m",
        TextStyle::Today => "\u{1b}[1;7m",
    };

    format!("{ansi}{value}\u{1b}[0m")
}

#[cfg(test)]
mod tests {
    use super::{
        CALENDAR_INDENT, CELL_WIDTH, RenderOptions, calendar_width, center, compact_cell_width,
        gregorian_range, month, today,
    };
    use crate::{calendar::MonthView, presentation::BsDigits};
    use chrono::NaiveDate;
    use unicode_width::UnicodeWidthStr;

    #[test]
    fn renders_a_readable_dual_date() {
        let ad_date = NaiveDate::from_ymd_opt(2026, 8, 13).expect("test date is valid");
        let view = MonthView::new(2083, 4, ad_date).expect("test month is valid");
        let cell = view.today().expect("test date is in the test month");

        assert_eq!(
            today(cell, RenderOptions::new(false, false, BsDigits::Devanagari)),
            "  श्रावण २८, २०८३\n  Shrawan 28, 2083 · Thursday, 13 August 2026\n"
        );
    }

    #[test]
    fn renders_a_stable_wide_month_grid_without_ansi_sequences() {
        let view = MonthView::new(2083, 4, date(2026, 8, 13)).expect("test month is valid");
        let rendered = month(
            &view,
            RenderOptions::new(false, false, BsDigits::Devanagari),
        );

        assert!(rendered.starts_with("  श्रावण २०८३ · Shrawan 2083\n  Jul 17–Aug 16, 2026\n\n"));
        assert!(rendered.contains("●२८"));
        assert!(rendered.contains("Aug 13"));
        assert!(!rendered.contains('\u{1b}'));
        assert_eq!(rendered.lines().count(), 17);
        let calendar_line_widths = rendered
            .lines()
            .skip(3)
            .map(UnicodeWidthStr::width)
            .collect::<Vec<_>>();
        assert!(
            calendar_line_widths.iter().all(|&width| width == 71),
            "calendar line widths: {calendar_line_widths:?}"
        );
    }

    #[test]
    fn compact_grid_uses_day_numbers_and_preserves_the_month_header() {
        let view = MonthView::new(2083, 4, date(2026, 8, 13)).expect("test month is valid");
        let rendered = month(&view, RenderOptions::new(true, false, BsDigits::Devanagari));

        assert!(rendered.starts_with("  श्रावण २०८३ · Shrawan 2083\n  Jul 17–Aug 16, 2026\n"));
        assert!(rendered.contains("●२८"));
        assert!(!rendered.contains("Aug 13"));
        assert!(
            rendered
                .lines()
                .any(|line| line.contains('9') && line.contains("10") && line.contains("15"))
        );
    }

    #[test]
    fn compact_grid_scales_to_fit_each_supported_terminal_width() {
        let view = MonthView::new(2083, 4, date(2026, 8, 13)).expect("test month is valid");

        for (terminal_width, expected_cell_width) in [
            (45, 5),
            (49, 5),
            (50, 6),
            (56, 6),
            (57, 7),
            (63, 7),
            (64, 8),
            (70, 8),
            (71, 9),
        ] {
            assert_eq!(compact_cell_width(terminal_width), expected_cell_width);

            for digits in [BsDigits::Devanagari, BsDigits::Latin] {
                let rendered = month(
                    &view,
                    RenderOptions::for_calendar(true, false, digits, terminal_width),
                );
                let line_widths = rendered
                    .lines()
                    .map(UnicodeWidthStr::width)
                    .collect::<Vec<_>>();
                let grid_width = CALENDAR_INDENT + calendar_width(expected_cell_width);

                assert!(
                    line_widths.iter().all(|&width| width <= terminal_width),
                    "terminal width {terminal_width}, line widths: {line_widths:?}"
                );
                assert!(
                    line_widths.iter().skip(3).all(|&width| width == grid_width),
                    "terminal width {terminal_width}, grid line widths: {:?}",
                    &line_widths[3..]
                );
            }
        }
    }

    #[test]
    fn formats_gregorian_ranges_across_months_and_years() {
        assert_eq!(
            gregorian_range(date(2026, 7, 17), date(2026, 8, 16)),
            "Jul 17–Aug 16, 2026"
        );
        assert_eq!(
            gregorian_range(date(2024, 12, 16), date(2025, 1, 13)),
            "Dec 16, 2024–Jan 13, 2025"
        );
    }

    #[test]
    fn styles_only_after_unicode_aware_cell_alignment() {
        let view = MonthView::new(2083, 4, date(2026, 8, 13)).expect("test month is valid");
        let plain = month(
            &view,
            RenderOptions::new(false, false, BsDigits::Devanagari),
        );
        let styled = month(&view, RenderOptions::new(false, true, BsDigits::Devanagari));

        assert_eq!(
            UnicodeWidthStr::width(center("●२८", CELL_WIDTH).as_str()),
            CELL_WIDTH
        );
        assert_eq!(
            UnicodeWidthStr::width(center("श्रावण", CELL_WIDTH).as_str()),
            CELL_WIDTH
        );
        assert!(styled.contains("\u{1b}[1;7m"));
        assert!(styled.contains("\u{1b}[2m"));
        assert!(!plain.contains('\u{1b}'));
    }

    #[test]
    fn latin_digits_preserve_nepali_month_names() {
        let view = MonthView::new(2083, 4, date(2026, 8, 13)).expect("test month is valid");
        let rendered = month(&view, RenderOptions::new(false, false, BsDigits::Latin));

        assert!(rendered.starts_with("  श्रावण 2083 · Shrawan 2083\n"));
        assert!(rendered.contains("●28"));
        assert!(!rendered.contains("●२८"));
    }

    fn date(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).expect("test Gregorian date is valid")
    }
}
