//! Bikram Sambat date validation and Gregorian conversion.

use std::{error::Error, fmt};

use chrono::{Duration, NaiveDate};

use crate::calendar::{
    FIRST_BS_YEAR, LAST_BS_YEAR, MONTH_LENGTHS, SUPPORTED_DAYS, YEAR_START_OFFSETS,
};

const ANCHOR_BS_YEAR: i32 = FIRST_BS_YEAR;
const LAST_BS_MONTH: u8 = 12;

/// A validated civil Bikram Sambat date within Patro's supported range.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct BsDate {
    year: i32,
    month: u8,
    day: u8,
}

impl BsDate {
    /// Creates a BS date after validating the year, month, and real month length.
    pub(crate) fn new(year: i32, month: u8, day: u8) -> Result<Self, DateError> {
        let month_length = days_in_month(year, month)?;

        if day == 0 || day > month_length {
            return Err(DateError::InvalidBsDay {
                year,
                month,
                day,
                month_length,
            });
        }

        Ok(Self { year, month, day })
    }

    pub(crate) const fn year(self) -> i32 {
        self.year
    }

    pub(crate) const fn month(self) -> u8 {
        self.month
    }

    pub(crate) const fn day(self) -> u8 {
        self.day
    }
}

/// Errors at the BS/Gregorian conversion boundary.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum DateError {
    UnsupportedBsYear {
        year: i32,
    },
    InvalidBsMonth {
        year: i32,
        month: u8,
    },
    InvalidBsDay {
        year: i32,
        month: u8,
        day: u8,
        month_length: u8,
    },
    UnsupportedGregorianDate {
        date: NaiveDate,
    },
    InvalidGregorianInput(String),
}

impl fmt::Display for DateError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedBsYear { year } => write!(
                formatter,
                "BS year {year} is outside the supported range {FIRST_BS_YEAR}–{LAST_BS_YEAR}"
            ),
            Self::InvalidBsMonth { year, month } => {
                write!(
                    formatter,
                    "BS month {month} is invalid for year {year}; expected 1–12"
                )
            }
            Self::InvalidBsDay {
                year,
                month,
                day,
                month_length,
            } => write!(
                formatter,
                "BS day {day} is invalid for {year}-{month:02}; expected 1–{month_length}"
            ),
            Self::UnsupportedGregorianDate { date } => write!(
                formatter,
                "Gregorian date {date} is outside Patro's supported range {}–{}",
                minimum_ad_date(),
                maximum_ad_date()
            ),
            Self::InvalidGregorianInput(input) => {
                write!(
                    formatter,
                    "{input:?} is not a Gregorian date in YYYY-MM-DD form"
                )
            }
        }
    }
}

impl Error for DateError {}

/// Converts a validated BS date to its Gregorian equivalent.
pub(crate) fn bs_to_ad(date: BsDate) -> NaiveDate {
    let year_index = year_index(date.year).expect("BsDate always contains a supported year");
    let month_index = usize::from(date.month - 1);
    let prior_month_days = MONTH_LENGTHS[year_index][..month_index]
        .iter()
        .map(|&days| u32::from(days))
        .sum::<u32>();
    let offset = YEAR_START_OFFSETS[year_index] + prior_month_days + u32::from(date.day - 1);

    anchor_ad_date()
        .checked_add_signed(Duration::days(i64::from(offset)))
        .expect("Patro's supported range is within Chrono's NaiveDate range")
}

/// Converts a Gregorian date to a validated BS date.
pub(crate) fn ad_to_bs(date: NaiveDate) -> Result<BsDate, DateError> {
    let day_offset = date.signed_duration_since(anchor_ad_date()).num_days();
    let offset =
        u32::try_from(day_offset).map_err(|_| DateError::UnsupportedGregorianDate { date })?;

    if offset >= SUPPORTED_DAYS {
        return Err(DateError::UnsupportedGregorianDate { date });
    }

    let year_index = YEAR_START_OFFSETS.partition_point(|&start| start <= offset) - 1;
    let mut day_in_year = offset - YEAR_START_OFFSETS[year_index];

    for (month_index, &days_in_month) in MONTH_LENGTHS[year_index].iter().enumerate() {
        if day_in_year < u32::from(days_in_month) {
            return BsDate::new(
                FIRST_BS_YEAR + i32::try_from(year_index).expect("year table fits in i32"),
                u8::try_from(month_index + 1).expect("month index is at most 12"),
                u8::try_from(day_in_year + 1).expect("BS month length is at most 32"),
            );
        }

        day_in_year -= u32::from(days_in_month);
    }

    unreachable!("the day offset is inside the selected BS year")
}

pub(crate) fn month_name_en(month: u8) -> Result<&'static str, DateError> {
    let month_index = month_index(month)?;
    Ok(crate::calendar::MONTH_NAMES_EN[month_index])
}

pub(crate) fn month_name_ne(month: u8) -> Result<&'static str, DateError> {
    let month_index = month_index(month)?;
    Ok(crate::calendar::MONTH_NAMES_NE[month_index])
}

pub(crate) fn minimum_ad_date() -> NaiveDate {
    anchor_ad_date()
}

pub(crate) fn maximum_ad_date() -> NaiveDate {
    anchor_ad_date()
        .checked_add_signed(Duration::days(i64::from(SUPPORTED_DAYS - 1)))
        .expect("Patro's supported range is within Chrono's NaiveDate range")
}

fn anchor_ad_date() -> NaiveDate {
    NaiveDate::from_ymd_opt(1913, 4, 13).expect("Patro's verified anchor date is valid")
}

fn year_index(year: i32) -> Result<usize, DateError> {
    if !(FIRST_BS_YEAR..=LAST_BS_YEAR).contains(&year) {
        return Err(DateError::UnsupportedBsYear { year });
    }

    usize::try_from(year - ANCHOR_BS_YEAR).map_err(|_| DateError::UnsupportedBsYear { year })
}

fn month_index(month: u8) -> Result<usize, DateError> {
    if !(1..=LAST_BS_MONTH).contains(&month) {
        return Err(DateError::InvalidBsMonth {
            year: ANCHOR_BS_YEAR,
            month,
        });
    }

    Ok(usize::from(month - 1))
}

/// Returns the real length of a supported BS month.
pub(crate) fn days_in_month(year: i32, month: u8) -> Result<u8, DateError> {
    let year_index = year_index(year)?;
    let month_index = month_index(month).map_err(|_| DateError::InvalidBsMonth { year, month })?;
    Ok(MONTH_LENGTHS[year_index][month_index])
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;

    use super::{
        BsDate, DateError, LAST_BS_MONTH, ad_to_bs, bs_to_ad, maximum_ad_date, minimum_ad_date,
    };
    use crate::calendar::{FIRST_BS_YEAR, LAST_BS_YEAR, MONTH_LENGTHS};

    #[test]
    fn converts_the_verified_anchor_date() {
        let anchor = BsDate::new(1970, 1, 1).expect("anchor is valid");
        assert_eq!(bs_to_ad(anchor), date(1913, 4, 13));
        assert_eq!(ad_to_bs(date(1913, 4, 13)), Ok(anchor));
    }

    #[test]
    fn converts_independently_sourced_golden_dates() {
        let golden_dates = [
            // medic/bikram-sambat README at 1aabdf9d6dd9ab560f289fc0427ae410cfd523c2.
            (
                BsDate::new(2073, 12, 15).expect("golden BS date is valid"),
                date(2017, 3, 28),
            ),
            // npdatetime README at a8a860a53006ac5d71c4b87fd8eadb8f5f724f54.
            (
                BsDate::new(2077, 5, 19).expect("golden BS date is valid"),
                date(2020, 9, 4),
            ),
            // medic/bikram-sambat README at 1aabdf9d6dd9ab560f289fc0427ae410cfd523c2.
            (
                BsDate::new(2081, 4, 9).expect("golden BS date is valid"),
                date(2024, 7, 24),
            ),
        ];

        for (bs_date, ad_date) in golden_dates {
            assert_eq!(bs_to_ad(bs_date), ad_date);
            assert_eq!(ad_to_bs(ad_date), Ok(bs_date));
        }
    }

    #[test]
    fn accepts_the_inclusive_supported_boundaries() {
        assert_eq!(
            ad_to_bs(minimum_ad_date()).expect("minimum date is supported"),
            BsDate::new(FIRST_BS_YEAR, 1, 1).expect("first BS date is valid")
        );

        let last_year = MONTH_LENGTHS[MONTH_LENGTHS.len() - 1];
        let last_day = last_year[last_year.len() - 1];
        assert_eq!(
            ad_to_bs(maximum_ad_date()).expect("maximum date is supported"),
            BsDate::new(LAST_BS_YEAR, 12, last_day).expect("last BS date is valid")
        );
    }

    #[test]
    fn rejects_invalid_bs_components_without_normalizing() {
        assert_eq!(
            BsDate::new(1969, 1, 1),
            Err(DateError::UnsupportedBsYear { year: 1969 })
        );
        assert!(matches!(
            BsDate::new(2083, 13, 1),
            Err(DateError::InvalidBsMonth {
                year: 2083,
                month: 13
            })
        ));
        assert!(matches!(
            BsDate::new(2083, 4, 32),
            Err(DateError::InvalidBsDay {
                year: 2083,
                month: 4,
                day: 32,
                month_length: 31,
            })
        ));
    }

    #[test]
    fn rejects_gregorian_dates_outside_the_supported_range() {
        assert!(matches!(
            ad_to_bs(date(1913, 4, 12)),
            Err(DateError::UnsupportedGregorianDate { .. })
        ));
        assert!(matches!(
            ad_to_bs(
                maximum_ad_date()
                    .succ_opt()
                    .expect("not Chrono's maximum date")
            ),
            Err(DateError::UnsupportedGregorianDate { .. })
        ));
    }

    #[test]
    fn every_supported_bs_date_round_trips() {
        for year in FIRST_BS_YEAR..=LAST_BS_YEAR {
            for month in 1..=LAST_BS_MONTH {
                let year_index =
                    usize::try_from(year - FIRST_BS_YEAR).expect("year is in supported range");
                let days_in_month = MONTH_LENGTHS[year_index][usize::from(month - 1)];
                for day in 1..=days_in_month {
                    let bs_date = BsDate::new(year, month, day).expect("table date is valid");
                    assert_eq!(ad_to_bs(bs_to_ad(bs_date)), Ok(bs_date));
                }
            }
        }
    }

    fn date(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).expect("test Gregorian date is valid")
    }
}
