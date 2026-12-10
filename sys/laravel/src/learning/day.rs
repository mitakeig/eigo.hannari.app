//! A calendar day in Asia/Tokyo, as a number of days since 1970-01-01.
//! Japan has no daylight saving time, so a fixed +9 h offset is exact.

const JST_OFFSET_SECONDS: i64 = 9 * 3600;
const SECONDS_PER_DAY: i64 = 86_400;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Day(pub i64);

impl Day {
    /// The Asia/Tokyo calendar day of a Unix timestamp (seconds, UTC).
    pub fn from_unix_seconds(seconds: i64) -> Day {
        Day((seconds + JST_OFFSET_SECONDS).div_euclid(SECONDS_PER_DAY))
    }

    /// Midnight (00:00 JST) at the start of this day, as a Unix timestamp.
    pub fn start_unix_seconds(self) -> i64 {
        self.0 * SECONDS_PER_DAY - JST_OFFSET_SECONDS
    }

    pub fn plus(self, days: i64) -> Day {
        Day(self.0 + days)
    }

    pub fn minus(self, days: i64) -> Day {
        Day(self.0 - days)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 2026-12-10 00:00:00 JST = 2026-12-09 15:00:00 UTC.
    const MIDNIGHT_JST: i64 = 1_796_828_400;

    #[test]
    fn midnight_in_tokyo_is_the_first_second_of_the_new_day() {
        let before = Day::from_unix_seconds(MIDNIGHT_JST - 1);
        let after = Day::from_unix_seconds(MIDNIGHT_JST);
        assert_eq!(after, before.plus(1));
        assert_eq!(after.start_unix_seconds(), MIDNIGHT_JST);
    }

    #[test]
    fn late_evening_utc_is_already_tomorrow_in_tokyo() {
        // 16:00 UTC on the 9th = 01:00 JST on the 10th.
        let utc_evening = MIDNIGHT_JST + 3600;
        assert_eq!(
            Day::from_unix_seconds(utc_evening),
            Day::from_unix_seconds(MIDNIGHT_JST)
        );
    }

    #[test]
    fn times_before_1970_round_down() {
        assert_eq!(Day::from_unix_seconds(-1), Day(0)); // 08:59:59 JST on 1970-01-01
        assert_eq!(Day::from_unix_seconds(-9 * 3600 - 1), Day(-1));
    }
}
