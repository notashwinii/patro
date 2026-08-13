//! Terminal layout and semantic style rendering.

use chrono::{Datelike, Weekday};
use unicode_width::UnicodeWidthStr;

use crate::{
    calendar::{CalendarCell, MonthView},
    date,
};

const CELL_WIDTH: usize = 9;
const CALENDAR_WIDTH: usize = CELL_WIDTH * 7 + 6;
const GREGORIAN_MONTH_NAMES: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

const GREGORIAN_MONTH_ABBREVIATIONS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

const WEEKDAY_HEADINGS: [&str; 7] = ["SUN", "MON", "TUE", "WED", "THU", "FRI", "SAT"];

const WEEKDAY_NAMES: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];

/// Output choices resolved by the command layer before rendering begins.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct RenderOptions {
    compact: bool,
    color_enabled: bool,
    bs_digits: BsDigits,
}

impl RenderOptions {
    pub(crate) const fn new(compact: bool, color_enabled: bool, bs_digits: BsDigits) -> Self {
        Self {
            compact,
            color_enabled,
            bs_digits,
        }
    }
}

/// The numeral system used for rendered Bikram Sambat values.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum BsDigits {
    Devanagari,
    Latin,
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
    let weekday = WEEKDAY_NAMES[weekday_index(cell.ad_date.weekday())];
    let ad_month = GREGORIAN_MONTH_NAMES[(cell.ad_date.month() - 1) as usize];

    let bs_line = format!(
        "{bs_month_ne} {}, {}",
        bs_numeral(cell.bs_date.day(), options.bs_digits),
        bs_numeral(cell.bs_date.year(), options.bs_digits),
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
        bs_numeral(view.bs_year, options.bs_digits),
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
        &week_heading_line(),
        TextStyle::Weekday,
        options.color_enabled,
    ));
    rendered.push('\n');
    rendered.push_str("  ");
    rendered.push_str(&style(
        &"─".repeat(CALENDAR_WIDTH),
        TextStyle::Divider,
        options.color_enabled,
    ));
    rendered.push('\n');

    for week in &view.weeks {
        rendered.push_str(&week_line(week, options.color_enabled, |cell| {
            let day = bs_numeral(cell.bs_date.day(), options.bs_digits);
            if cell.is_today {
                (format!("●{day}"), TextStyle::Today)
            } else {
                (day, TextStyle::BsDate)
            }
        }));
        rendered.push_str(&week_line(week, options.color_enabled, |cell| {
            let label = if options.compact {
                cell.ad_date.day().to_string()
            } else {
                let month = GREGORIAN_MONTH_ABBREVIATIONS[(cell.ad_date.month() - 1) as usize];
                format!("{month} {}", cell.ad_date.day())
            };
            (label, TextStyle::AdDate)
        }));
    }

    rendered
}

fn gregorian_range(start: chrono::NaiveDate, end: chrono::NaiveDate) -> String {
    let start_month = GREGORIAN_MONTH_ABBREVIATIONS[(start.month() - 1) as usize];
    let end_month = GREGORIAN_MONTH_ABBREVIATIONS[(end.month() - 1) as usize];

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

fn week_heading_line() -> String {
    let headings = WEEKDAY_HEADINGS.map(center);
    headings.join(" ")
}

fn week_line(
    week: &[Option<CalendarCell>; 7],
    color_enabled: bool,
    format_cell: impl Fn(&CalendarCell) -> (String, TextStyle),
) -> String {
    let cells = week.map(|cell| {
        cell.map_or_else(
            || " ".repeat(CELL_WIDTH),
            |cell| {
                let (label, text_style) = format_cell(&cell);
                style(&center(&label), text_style, color_enabled)
            },
        )
    });
    format!("  {}\n", cells.join(" "))
}

fn center(value: &str) -> String {
    let display_width = UnicodeWidthStr::width(value);
    let remaining_width = CELL_WIDTH
        .checked_sub(display_width)
        .expect("calendar cell labels fit their fixed display width");
    let leading = remaining_width / 2;
    let trailing = remaining_width - leading;

    format!("{}{}{}", " ".repeat(leading), value, " ".repeat(trailing))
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

fn bs_numeral(value: impl std::fmt::Display, digits: BsDigits) -> String {
    let latin = value.to_string();

    match digits {
        BsDigits::Devanagari => latin
            .chars()
            .map(|character| match character {
                '0' => '०',
                '1' => '१',
                '2' => '२',
                '3' => '३',
                '4' => '४',
                '5' => '५',
                '6' => '६',
                '7' => '७',
                '8' => '८',
                '9' => '९',
                other => other,
            })
            .collect(),
        BsDigits::Latin => latin,
    }
}

const fn weekday_index(weekday: Weekday) -> usize {
    match weekday {
        Weekday::Mon => 0,
        Weekday::Tue => 1,
        Weekday::Wed => 2,
        Weekday::Thu => 3,
        Weekday::Fri => 4,
        Weekday::Sat => 5,
        Weekday::Sun => 6,
    }
}

#[cfg(test)]
mod tests {
    use super::{BsDigits, CELL_WIDTH, RenderOptions, center, gregorian_range, month, today};
    use crate::calendar::MonthView;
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

        assert_eq!(UnicodeWidthStr::width(center("●२८").as_str()), CELL_WIDTH);
        assert_eq!(UnicodeWidthStr::width(center("श्रावण").as_str()), CELL_WIDTH);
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
