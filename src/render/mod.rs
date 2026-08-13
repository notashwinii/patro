//! Terminal layout and semantic style rendering.

use chrono::{Datelike, Weekday};

use crate::{calendar::CalendarCell, date};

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

const WEEKDAY_NAMES: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];

/// Renders one readable, dual-calendar date summary without terminal styling.
pub(crate) fn today(cell: &CalendarCell) -> String {
    let bs_month_ne = date::month_name_ne(cell.bs_date.month()).expect("BsDate month is valid");
    let bs_month_en = date::month_name_en(cell.bs_date.month()).expect("BsDate month is valid");
    let weekday = WEEKDAY_NAMES[weekday_index(cell.ad_date.weekday())];
    let ad_month = GREGORIAN_MONTH_NAMES[(cell.ad_date.month() - 1) as usize];

    format!(
        "  {bs_month_ne} {}, {}\n  {bs_month_en} {}, {} · {weekday}, {} {ad_month} {}\n",
        devanagari(cell.bs_date.day()),
        devanagari(cell.bs_date.year()),
        cell.bs_date.day(),
        cell.bs_date.year(),
        cell.ad_date.day(),
        cell.ad_date.year(),
    )
}

fn devanagari(value: impl std::fmt::Display) -> String {
    value
        .to_string()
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
        .collect()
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
    use super::today;
    use crate::calendar::MonthView;
    use chrono::NaiveDate;

    #[test]
    fn renders_a_readable_dual_date() {
        let ad_date = NaiveDate::from_ymd_opt(2026, 8, 13).expect("test date is valid");
        let view = MonthView::new(2083, 4, ad_date).expect("test month is valid");
        let cell = view.today().expect("test date is in the test month");

        assert_eq!(
            today(cell),
            "  श्रावण २८, २०८३\n  Shrawan 28, 2083 · Thursday, 13 August 2026\n"
        );
    }
}
