//! Presentation-neutral Bikram Sambat month layout.

use chrono::{Datelike, Duration, NaiveDate};

use crate::date::{self, BsDate, DateError};

const DAYS_PER_WEEK: usize = 7;

/// One populated day in a dual-calendar month view.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct CalendarCell {
    pub(crate) bs_date: BsDate,
    pub(crate) ad_date: NaiveDate,
    pub(crate) is_today: bool,
}

/// A Sunday-first calendar layout for a single BS month.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct MonthView {
    pub(crate) bs_year: i32,
    pub(crate) bs_month: u8,
    pub(crate) ad_start: NaiveDate,
    pub(crate) ad_end: NaiveDate,
    pub(crate) weeks: Vec<[Option<CalendarCell>; DAYS_PER_WEEK]>,
}

impl MonthView {
    /// Builds a BS month using the supplied Gregorian date as the today marker.
    pub(crate) fn new(bs_year: i32, bs_month: u8, today: NaiveDate) -> Result<Self, DateError> {
        let first_bs_date = BsDate::new(bs_year, bs_month, 1)?;
        let days_in_month = date::days_in_month(bs_year, bs_month)?;
        let last_bs_date = BsDate::new(bs_year, bs_month, days_in_month)?;
        let ad_start = date::bs_to_ad(first_bs_date);
        let ad_end = date::bs_to_ad(last_bs_date);
        let first_weekday = usize::try_from(ad_start.weekday().num_days_from_sunday())
            .expect("weekday index is at most six");
        let week_count = (first_weekday + usize::from(days_in_month)).div_ceil(DAYS_PER_WEEK);
        let mut weeks = vec![[None; DAYS_PER_WEEK]; week_count];

        for bs_day in 1..=days_in_month {
            let bs_date = BsDate::new(bs_year, bs_month, bs_day)?;
            let ad_date = ad_start
                .checked_add_signed(Duration::days(i64::from(bs_day - 1)))
                .expect("a supported BS month is within Chrono's NaiveDate range");
            let cell_index = first_weekday + usize::from(bs_day - 1);
            let week_index = cell_index / DAYS_PER_WEEK;
            let weekday_index = cell_index % DAYS_PER_WEEK;

            weeks[week_index][weekday_index] = Some(CalendarCell {
                bs_date,
                ad_date,
                is_today: ad_date == today,
            });
        }

        Ok(Self {
            bs_year,
            bs_month,
            ad_start,
            ad_end,
            weeks,
        })
    }

    /// Returns the marked current-date cell when the injected date is in this month.
    pub(crate) fn today(&self) -> Option<&CalendarCell> {
        self.weeks
            .iter()
            .flatten()
            .flatten()
            .find(|cell| cell.is_today)
    }
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;

    use super::MonthView;
    use crate::date::{BsDate, DateError};

    #[test]
    fn places_the_first_day_on_its_sunday_first_weekday() {
        let view = month(2083, 4, date(2026, 8, 13));

        assert_eq!(view.ad_start, date(2026, 7, 17));
        assert!(view.weeks[0][..5].iter().all(Option::is_none));
        assert_eq!(
            view.weeks[0][5],
            Some(cell(2083, 4, 1, date(2026, 7, 17), false))
        );
    }

    #[test]
    fn creates_five_and_six_week_months_without_empty_middle_cells() {
        let five_week_view = month(2083, 5, date(2026, 8, 13));
        let six_week_view = month(2083, 4, date(2026, 8, 13));

        assert_eq!(five_week_view.weeks.len(), 5);
        assert_eq!(six_week_view.weeks.len(), 6);
        assert_no_empty_cells_between_days(&five_week_view);
        assert_no_empty_cells_between_days(&six_week_view);
    }

    #[test]
    fn handles_a_gregorian_year_transition() {
        let view = month(2081, 9, date(2025, 1, 1));

        assert_eq!(view.ad_start, date(2024, 12, 16));
        assert_eq!(view.ad_end, date(2025, 1, 13));
        assert_eq!(
            view.today(),
            Some(&cell(2081, 9, 17, date(2025, 1, 1), true))
        );
    }

    #[test]
    fn marks_today_only_when_it_is_inside_the_month() {
        let inside = month(2083, 4, date(2026, 8, 13));
        let outside = month(2083, 4, date(2026, 8, 17));

        assert_eq!(
            inside.today(),
            Some(&cell(2083, 4, 28, date(2026, 8, 13), true))
        );
        assert_eq!(outside.today(), None);
    }

    #[test]
    fn includes_each_bs_day_once_and_gregorian_dates_increase() {
        let view = month(2083, 4, date(2026, 8, 13));
        let cells = cells(&view);

        assert_eq!(cells.len(), 31);
        assert_eq!(
            cells
                .iter()
                .map(|cell| cell.bs_date.day())
                .collect::<Vec<_>>(),
            (1..=31).collect::<Vec<_>>()
        );
        assert!(cells.windows(2).all(|pair| {
            pair[1]
                .ad_date
                .signed_duration_since(pair[0].ad_date)
                .num_days()
                == 1
        }));
    }

    #[test]
    fn rejects_an_unsupported_month_without_building_a_partial_view() {
        assert!(matches!(
            MonthView::new(2083, 13, date(2026, 8, 13)),
            Err(DateError::InvalidBsMonth {
                year: 2083,
                month: 13,
            })
        ));
    }

    fn month(year: i32, month: u8, today: NaiveDate) -> MonthView {
        MonthView::new(year, month, today).expect("test BS month is valid")
    }

    fn cell(
        bs_year: i32,
        bs_month: u8,
        bs_day: u8,
        ad_date: NaiveDate,
        is_today: bool,
    ) -> super::CalendarCell {
        super::CalendarCell {
            bs_date: BsDate::new(bs_year, bs_month, bs_day).expect("test BS date is valid"),
            ad_date,
            is_today,
        }
    }

    fn cells(view: &MonthView) -> Vec<super::CalendarCell> {
        view.weeks.iter().flatten().flatten().copied().collect()
    }

    fn assert_no_empty_cells_between_days(view: &MonthView) {
        let cells = view.weeks.iter().flatten().collect::<Vec<_>>();
        let first_day = cells
            .iter()
            .position(|cell| cell.is_some())
            .expect("month has a first day");
        let last_day = cells
            .iter()
            .rposition(|cell| cell.is_some())
            .expect("month has a last day");

        assert!(
            cells[first_day..=last_day]
                .iter()
                .all(|cell| cell.is_some())
        );
    }

    fn date(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).expect("test Gregorian date is valid")
    }
}
