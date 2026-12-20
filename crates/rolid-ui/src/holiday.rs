//! The holiday look (ADR 0029): from 20 December to 6 January inclusive, by
//! the local date, the icon of the program has a star of Bethlehem.

use chrono::{Datelike, NaiveDate};

/// The date is checked this often while the program runs (a program running
/// over midnight of 19/20 December or 6/7 January changes its icon).
pub const CHECK: std::time::Duration = std::time::Duration::from_secs(60);

/// The season of the star: 20 December to 6 January inclusive.
pub fn is_holiday(d: NaiveDate) -> bool {
    let _ = d.month();
    false
}

/// The date of an instant where its clock is (not UTC).
pub fn local_date<Tz: chrono::TimeZone>(t: &chrono::DateTime<Tz>) -> NaiveDate {
    t.date_naive()
}

/// Today by the local clock.
pub fn local_today() -> NaiveDate {
    local_date(&chrono::Local::now())
}

/// A date set for screenshots and manual checks (`ROLIDSCP_DATE=2026-12-24`),
/// read only by builds for development: a release always uses the clock.
pub fn date_from_env() -> Option<NaiveDate> {
    if !cfg!(debug_assertions) {
        return None;
    }
    let v = std::env::var("ROLIDSCP_DATE").ok()?;
    let d = NaiveDate::parse_from_str(v.trim(), "%Y-%m-%d").ok();
    if let Some(d) = d {
        tracing::info!("holiday look: the date is set to {d} (ROLIDSCP_DATE)");
    }
    d
}

/// What the window shows: the date that counts, when it was checked, and the
/// icon sent to the window.
#[derive(Debug, Default)]
pub struct HolidayState {
    /// A fixed date (tests, screenshots); `None` = the local clock.
    pub today: Option<NaiveDate>,
    /// The season, as checked last.
    pub season: bool,
    pub last_check: Option<std::time::Instant>,
    /// The window icon sent last: with the star or without (`None` = none yet).
    pub sent: Option<bool>,
}

impl HolidayState {
    pub fn today(&self) -> NaiveDate {
        self.today.unwrap_or_else(local_today)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    /// The owner's boundaries: 19. 12. no, 20. 12. yes, 6. 1. yes, 7. 1. no.
    #[test]
    #[ignore = "ADR 0029: tests first, not implemented yet"]
    fn the_season_is_20_december_to_6_january() {
        for y in [2026, 2027, 2028] {
            assert!(!is_holiday(d(y, 12, 19)), "{y}-12-19");
            assert!(is_holiday(d(y, 12, 20)), "{y}-12-20");
            assert!(is_holiday(d(y, 12, 24)), "{y}-12-24");
            assert!(is_holiday(d(y, 12, 31)), "{y}-12-31");
            assert!(is_holiday(d(y + 1, 1, 1)), "{}-01-01", y + 1);
            assert!(is_holiday(d(y + 1, 1, 6)), "{}-01-06", y + 1);
            assert!(!is_holiday(d(y + 1, 1, 7)), "{}-01-07", y + 1);
            assert!(!is_holiday(d(y, 6, 15)), "summer");
            assert!(!is_holiday(d(y, 11, 30)) && !is_holiday(d(y, 2, 6)), "the months next to it");
        }
        assert!(!is_holiday(d(2028, 2, 29)), "a leap day");
    }

    /// The local date counts, not UTC: 23:30 UTC on 19 December is already the
    /// 20th in Prague, 00:30 in Prague on 7 January is still the 6th in UTC.
    #[test]
    #[ignore = "ADR 0029: tests first, not implemented yet"]
    fn the_local_date_counts() {
        use chrono::{FixedOffset, TimeZone, Utc};
        let prague = FixedOffset::east_opt(3600).unwrap();
        let season = |t: &chrono::DateTime<FixedOffset>| is_holiday(local_date(t));
        let utc = FixedOffset::east_opt(0).unwrap();
        let t = Utc.with_ymd_and_hms(2026, 12, 19, 23, 30, 0).unwrap();
        assert!(!season(&t.with_timezone(&utc)), "UTC: still the 19th");
        assert!(season(&t.with_timezone(&prague)), "Prague: the 20th");
        let t = prague.with_ymd_and_hms(2027, 1, 7, 0, 30, 0).unwrap();
        assert!(!season(&t), "Prague: the 7th");
        assert!(season(&t.with_timezone(&utc)), "UTC: still the 6th");
    }
}
