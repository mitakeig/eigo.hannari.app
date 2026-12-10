//! Weekly accuracy for the Tower screen's 4-week chart.
//!
//! Weeks are **sliding 7-day windows ending today** (the same idea as the streak window), not
//! calendar weeks: the newest bar is "the last 7 days", the one before is the 7 days before that.
//! The result is ordered oldest to newest.

use super::day::Day;

pub const WEEKS: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TrendAttempt {
    /// Unix seconds (UTC).
    pub at: i64,
    pub correct: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WeekAccuracy {
    pub first_day: Day,
    pub last_day: Day,
    pub attempts: usize,
    pub correct: usize,
}

impl WeekAccuracy {
    /// Whole percent, or `None` for a week without answers (shown as a gap, not 0%).
    pub fn percent(&self) -> Option<u32> {
        (self.correct * 100 + self.attempts / 2)
            .checked_div(self.attempts)
            .map(|p| p as u32)
    }
}

pub fn last_weeks(attempts: &[TrendAttempt], today: Day) -> Vec<WeekAccuracy> {
    (0..WEEKS as i64)
        .rev()
        .map(|weeks_back| {
            let last_day = today.minus(weeks_back * 7);
            let first_day = last_day.minus(6);
            let in_week = attempts.iter().filter(|a| {
                let d = Day::from_unix_seconds(a.at);
                d >= first_day && d <= last_day
            });
            let (n, c) = in_week.fold((0, 0), |(n, c), a| (n + 1, c + a.correct as usize));
            WeekAccuracy {
                first_day,
                last_day,
                attempts: n,
                correct: c,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const TODAY: Day = Day(20_000);

    fn at(days_back: i64, correct: bool) -> TrendAttempt {
        TrendAttempt {
            at: TODAY.minus(days_back).start_unix_seconds() + 12 * 3600,
            correct,
        }
    }

    #[test]
    fn four_windows_oldest_first_each_7_days() {
        let w = last_weeks(&[], TODAY);
        assert_eq!(w.len(), 4);
        assert_eq!(w[3].last_day, TODAY);
        assert_eq!(w[3].first_day, TODAY.minus(6));
        assert_eq!(w[2].last_day, TODAY.minus(7));
        assert_eq!(w[0].first_day, TODAY.minus(27));
    }

    #[test]
    fn a_week_without_answers_has_no_percent() {
        assert!(last_weeks(&[], TODAY).iter().all(|w| w.percent().is_none()));
    }

    #[test]
    fn accuracy_per_window() {
        let a = [
            at(0, true),
            at(3, false),
            at(6, true),
            at(7, false),
            at(20, true),
            at(27, true),
        ];
        let w = last_weeks(&a, TODAY);
        assert_eq!(w[3].percent(), Some(67)); // 2 of 3 in the last 7 days
        assert_eq!(w[2].percent(), Some(0)); // day 7 back: 0 of 1
        assert_eq!(w[1].percent(), Some(100)); // day 20 back (days 14..20)
        assert_eq!(w[0].percent(), Some(100)); // day 27 back
    }

    #[test]
    fn answers_older_than_28_days_and_in_the_future_are_ignored() {
        let w = last_weeks(&[at(28, true), at(-1, true)], TODAY);
        assert!(w.iter().all(|x| x.attempts == 0));
    }

    #[test]
    fn the_window_boundary_uses_tokyo_days() {
        // 23:30 JST six days back is still inside the newest window; 23:30 JST seven days back is not.
        let edge = |d: i64| TrendAttempt {
            at: TODAY.minus(d).start_unix_seconds() + 23 * 3600 + 1800,
            correct: true,
        };
        let w = last_weeks(&[edge(6), edge(7)], TODAY);
        assert_eq!(w[3].attempts, 1);
        assert_eq!(w[2].attempts, 1);
    }
}
