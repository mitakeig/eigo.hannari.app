//! Streak (spec §6): a day counts if at least one round was finished; one rest day per 7 days
//! is forgiven.
//!
//! **The 7-day window is a sliding window, not a calendar week.** Any 7 consecutive days may
//! contain at most one missed day; so two missed days must be at least 7 days apart, otherwise
//! the streak breaks at the older miss. The streak length is the number of days with a finished
//! round in the unbroken run (forgiven rest days are not counted, and not subtracted).
//!
//! Today: if today has no finished round yet, today is simply pending (not a miss) and the run is
//! measured from yesterday, so the streak is still alive and the student can extend it.

use std::collections::HashSet;

use super::day::Day;

/// A missed day may be forgiven when the previous forgiven miss is at least this many days away.
pub const FORGIVE_EVERY_DAYS: i64 = 7;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StreakInfo {
    /// Days with a finished round in the current run.
    pub days: u32,
    pub done_today: bool,
}

/// `active_days`: every Tokyo day on which at least one round was finished (any order, duplicates fine).
pub fn compute(active_days: &[Day], today: Day) -> StreakInfo {
    let active: HashSet<Day> = active_days.iter().copied().filter(|d| *d <= today).collect();
    let done_today = active.contains(&today);
    let Some(&earliest) = active.iter().min() else {
        return StreakInfo { days: 0, done_today };
    };

    let mut day = if done_today { today } else { today.minus(1) };
    let mut count = 0u32;
    let mut last_forgiven: Option<Day> = None;

    while day >= earliest {
        if active.contains(&day) {
            count += 1;
        } else {
            if let Some(prev) = last_forgiven
                && prev.0 - day.0 < FORGIVE_EVERY_DAYS
            {
                break; // second miss inside the same 7-day window
            }
            last_forgiven = Some(day);
        }
        day = day.minus(1);
    }

    StreakInfo {
        days: count,
        done_today,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TODAY: Day = Day(20_000);

    fn days(offsets_back: &[i64]) -> Vec<Day> {
        offsets_back.iter().map(|n| TODAY.minus(*n)).collect()
    }

    fn streak(offsets_back: &[i64]) -> u32 {
        compute(&days(offsets_back), TODAY).days
    }

    #[test]
    fn no_activity_is_zero() {
        assert_eq!(
            compute(&[], TODAY),
            StreakInfo {
                days: 0,
                done_today: false
            }
        );
    }

    #[test]
    fn consecutive_days_including_today() {
        assert_eq!(
            compute(&days(&[0, 1, 2]), TODAY),
            StreakInfo {
                days: 3,
                done_today: true
            }
        );
    }

    #[test]
    fn today_not_done_yet_does_not_break_the_streak() {
        assert_eq!(
            compute(&days(&[1, 2, 3]), TODAY),
            StreakInfo {
                days: 3,
                done_today: false
            }
        );
    }

    #[test]
    fn one_rest_day_is_forgiven() {
        // today, (yesterday missed), 2, 3 days ago
        assert_eq!(streak(&[0, 2, 3]), 3);
    }

    #[test]
    fn two_rest_days_in_a_row_break_the_streak() {
        // today, then misses at 1 and 2 days ago: the older streak does not connect.
        assert_eq!(streak(&[0, 3, 4, 5]), 1);
    }

    #[test]
    fn two_rest_days_within_7_days_break_at_the_second_miss() {
        // misses at 1 and 4 days ago (3 apart). Run: today(1), 2 and 3 ago (2) then 4 is the second miss.
        assert_eq!(streak(&[0, 2, 3, 5, 6]), 3);
    }

    #[test]
    fn two_rest_days_exactly_7_days_apart_are_both_forgiven() {
        // misses at 1 and 8 days ago; active 0, 2..=7, 9, 10.
        let mut offsets = vec![0];
        offsets.extend(2..=7);
        offsets.extend([9, 10]);
        assert_eq!(streak(&offsets), 1 + 6 + 2);
    }

    #[test]
    fn two_rest_days_6_days_apart_break() {
        // misses at 1 and 7 days ago.
        let mut offsets = vec![0];
        offsets.extend(2..=6);
        offsets.extend([8, 9]);
        assert_eq!(streak(&offsets), 1 + 5);
    }

    #[test]
    fn a_rest_day_just_yesterday_with_today_pending_keeps_the_run_alive() {
        // today pending, yesterday missed (forgiven), 2 and 3 days ago done.
        assert_eq!(
            compute(&days(&[2, 3]), TODAY),
            StreakInfo {
                days: 2,
                done_today: false
            }
        );
    }

    #[test]
    fn today_pending_and_yesterday_and_the_day_before_missed_is_zero() {
        let info = compute(&days(&[3, 4]), TODAY);
        assert_eq!(info.days, 0);
    }

    #[test]
    fn a_long_gap_ends_the_old_streak() {
        assert_eq!(streak(&[0, 10, 11, 12]), 1);
    }

    #[test]
    fn duplicates_future_days_and_order_do_not_matter() {
        let mut d = days(&[2, 0, 1, 1, 0]);
        d.push(TODAY.plus(3)); // ignored
        assert_eq!(compute(&d, TODAY).days, 3);
    }

    #[test]
    fn only_old_activity_gives_zero() {
        assert_eq!(streak(&[30]), 0);
    }
}
