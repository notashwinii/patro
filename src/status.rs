//! ANSI-free status-bar output protocols.

use chrono::{Datelike, NaiveDate};
use serde::Serialize;

use crate::{
    date::{self, BsDate},
    presentation::{self, BsDigits},
};

const CSS_CLASS: &str = "patro";

/// Selects the protocol required by a status-bar consumer.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum StatusFormat {
    Text,
    Waybar,
}

/// Renders one newline-terminated status-bar payload with no ANSI sequences.
pub(crate) fn render(
    ad_date: NaiveDate,
    bs_date: BsDate,
    format: StatusFormat,
    digits: BsDigits,
) -> String {
    let text = text(ad_date, bs_date, digits);

    match format {
        StatusFormat::Text => format!("{text}\n"),
        StatusFormat::Waybar => waybar(text, ad_date, bs_date, digits),
    }
}

fn text(ad_date: NaiveDate, bs_date: BsDate, digits: BsDigits) -> String {
    let bs_day = presentation::bs_numeral(i32::from(bs_date.day()), digits);
    let bs_month = date::month_name_ne(bs_date.month()).expect("BsDate month is valid");
    let ad_month = presentation::gregorian_month_abbreviation(ad_date.month());

    format!("{bs_day} {bs_month} · {ad_month} {}", ad_date.day())
}

fn waybar(text: String, ad_date: NaiveDate, bs_date: BsDate, digits: BsDigits) -> String {
    let payload = WaybarPayload {
        text,
        tooltip: tooltip(ad_date, bs_date, digits),
        class: CSS_CLASS,
    };
    let json =
        serde_json::to_string(&payload).expect("Waybar payload contains only serializable strings");

    format!("{json}\n")
}

fn tooltip(ad_date: NaiveDate, bs_date: BsDate, digits: BsDigits) -> String {
    let weekday = presentation::weekday_name(ad_date.weekday());
    let ad_month = presentation::gregorian_month_name(ad_date.month());
    let bs_day = presentation::bs_numeral(i32::from(bs_date.day()), digits);
    let bs_month = date::month_name_ne(bs_date.month()).expect("BsDate month is valid");
    let bs_year = presentation::bs_numeral(bs_date.year(), digits);

    format!(
        "{weekday}, {ad_month} {}, {}\n{bs_day} {bs_month} {bs_year}",
        ad_date.day(),
        ad_date.year(),
    )
}

#[derive(Serialize)]
struct WaybarPayload {
    text: String,
    tooltip: String,
    #[serde(rename = "class")]
    class: &'static str,
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;
    use serde_json::Value;

    use crate::{date, presentation::BsDigits};

    use super::{CSS_CLASS, StatusFormat, render};

    #[test]
    fn text_status_is_a_single_plain_line() {
        let output = render(
            ad_date(),
            bs_date(),
            StatusFormat::Text,
            BsDigits::Devanagari,
        );

        assert_eq!(output, "२८ श्रावण · Aug 13\n");
        assert!(!output.contains('\u{1b}'));
        assert_eq!(output.lines().count(), 1);
    }

    #[test]
    fn waybar_status_is_a_single_json_object() {
        let output = render(
            ad_date(),
            bs_date(),
            StatusFormat::Waybar,
            BsDigits::Devanagari,
        );

        assert_eq!(output.lines().count(), 1);
        let payload: Value = serde_json::from_str(output.trim_end()).expect("Waybar JSON is valid");
        assert_eq!(payload["text"], "२८ श्रावण · Aug 13");
        assert_eq!(
            payload["tooltip"],
            "Thursday, August 13, 2026\n२८ श्रावण २०८३"
        );
        assert_eq!(payload["class"], CSS_CLASS);
    }

    #[test]
    fn latin_digits_apply_to_both_status_protocols() {
        let output = render(ad_date(), bs_date(), StatusFormat::Waybar, BsDigits::Latin);

        assert!(output.contains("28 श्रावण · Aug 13"));
        assert!(output.contains("28 श्रावण 2083"));
        assert!(!output.contains("२८"));
    }

    fn ad_date() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 8, 13).expect("test Gregorian date is valid")
    }

    fn bs_date() -> date::BsDate {
        date::ad_to_bs(ad_date()).expect("test Gregorian date is supported")
    }
}
