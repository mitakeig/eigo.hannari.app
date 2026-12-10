//! All calendar days in this app are Asia/Tokyo days (daily progress, streak, review due dates).
//! Laravel Rust stores and computes in UTC and has no app-wide timezone, so every place that needs a
//! "day" goes through this module.

use laravel::time::Timestamp;
use laravel::time::civil::Date;

pub const APP_TIMEZONE: &str = "Asia/Tokyo";

/// The Asia/Tokyo calendar day of an instant.
pub fn tokyo_date(at: &Timestamp) -> Date {
    at.in_tz(APP_TIMEZONE)
        .expect("Asia/Tokyo is in the bundled IANA database")
        .date()
}

/// Today in Asia/Tokyo (uses `laravel::now()`, so tests can move the clock).
pub fn today() -> Date {
    tokyo_date(&laravel::now().timestamp())
}

/// The learning module's day number for a calendar date.
pub fn day_of(date: Date) -> crate::learning::Day {
    let start = date
        .at(0, 0, 0, 0)
        .in_tz(APP_TIMEZONE)
        .expect("Asia/Tokyo is in the bundled IANA database")
        .timestamp();
    crate::learning::Day::from_unix_seconds(start.as_second())
}

/// Today as a learning day (uses `laravel::now()`).
pub fn today_day() -> crate::learning::Day {
    crate::learning::Day::from_unix_seconds(laravel::now().timestamp().as_second())
}

#[cfg(test)]
mod tests {
    use super::*;
    use laravel::time::civil;

    #[test]
    fn a_late_evening_utc_moment_is_already_the_next_day_in_tokyo() {
        // 2026-12-10 16:00 UTC = 2026-12-11 01:00 JST
        let at = civil::date(2026, 12, 10)
            .at(16, 0, 0, 0)
            .in_tz("UTC")
            .unwrap()
            .timestamp();
        assert_eq!(tokyo_date(&at), civil::date(2026, 12, 11));
    }

    #[test]
    fn a_morning_utc_moment_is_the_same_day_in_tokyo() {
        let at = civil::date(2026, 12, 10)
            .at(2, 0, 0, 0)
            .in_tz("UTC")
            .unwrap()
            .timestamp();
        assert_eq!(tokyo_date(&at), civil::date(2026, 12, 10));
    }
}
