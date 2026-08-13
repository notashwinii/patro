//! Shared formatting primitives for Patro's terminal and status-bar output.

use chrono::Weekday;

const DEVANAGARI_DIGITS: [char; 10] = ['०', '१', '२', '३', '४', '५', '६', '७', '८', '९'];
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

/// The numeral system used for rendered Bikram Sambat values.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum BsDigits {
    Devanagari,
    Latin,
}

/// Formats a Bikram Sambat value using the selected numeral system.
pub(crate) fn bs_numeral(value: i32, digits: BsDigits) -> String {
    let latin = value.to_string();

    match digits {
        BsDigits::Latin => latin,
        BsDigits::Devanagari => latin
            .chars()
            .map(|character| match character {
                '0'..='9' => DEVANAGARI_DIGITS[(character as u8 - b'0') as usize],
                _ => character,
            })
            .collect(),
    }
}

/// Returns the full English Gregorian month name for a valid month number.
pub(crate) fn gregorian_month_name(month: u32) -> &'static str {
    GREGORIAN_MONTH_NAMES[(month - 1) as usize]
}

/// Returns the abbreviated English Gregorian month name for a valid month number.
pub(crate) fn gregorian_month_abbreviation(month: u32) -> &'static str {
    GREGORIAN_MONTH_ABBREVIATIONS[(month - 1) as usize]
}

/// Returns the full English weekday name.
pub(crate) const fn weekday_name(weekday: Weekday) -> &'static str {
    match weekday {
        Weekday::Mon => "Monday",
        Weekday::Tue => "Tuesday",
        Weekday::Wed => "Wednesday",
        Weekday::Thu => "Thursday",
        Weekday::Fri => "Friday",
        Weekday::Sat => "Saturday",
        Weekday::Sun => "Sunday",
    }
}

#[cfg(test)]
mod tests {
    use chrono::Weekday;

    use super::{
        BsDigits, bs_numeral, gregorian_month_abbreviation, gregorian_month_name, weekday_name,
    };

    #[test]
    fn formats_bs_values_in_both_numeral_systems() {
        assert_eq!(bs_numeral(2083, BsDigits::Devanagari), "२०८३");
        assert_eq!(bs_numeral(2083, BsDigits::Latin), "2083");
    }

    #[test]
    fn provides_stable_gregorian_labels() {
        assert_eq!(gregorian_month_name(8), "August");
        assert_eq!(gregorian_month_abbreviation(8), "Aug");
        assert_eq!(weekday_name(Weekday::Thu), "Thursday");
    }
}
