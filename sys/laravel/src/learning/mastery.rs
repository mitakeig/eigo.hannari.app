//! Topic mastery (spec §6).
//!
//! - Mastery = accuracy over the last 20 attempts in the topic.
//! - Locked in: at least 70% over the last 20 and at least 10 attempts.
//! - Building now: the lowest-mastery topic among those with at least 5 attempts.
//! - Fewer than 5 attempts: not measured (never shown as 0%).
//!
//! Percentages are compared as exact fractions (no rounding), so 14/20 is exactly 70%.

pub const WINDOW: usize = 20;
pub const MEASURED_MIN_ATTEMPTS: usize = 5;
pub const LOCKED_MIN_ATTEMPTS: usize = 10;
/// Locked in at `correct * 100 >= LOCKED_PERCENT * n`.
pub const LOCKED_PERCENT: usize = 70;

/// One answer, for mastery. Attempts need not be sorted; the latest by `at` count.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TopicAttempt {
    pub topic_id: u64,
    pub correct: bool,
    /// Unix seconds, used only for ordering. Ties keep the input order (later in the slice = later).
    pub at: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    /// Fewer than 5 attempts. Show "not measured", never 0%.
    NotMeasured,
    Measured,
    LockedIn,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TopicMastery {
    pub topic_id: u64,
    /// All attempts ever in the topic.
    pub total_attempts: usize,
    /// Attempts inside the window (the last 20).
    pub window_attempts: usize,
    pub window_correct: usize,
    pub status: Status,
}

impl TopicMastery {
    /// The mastery as a whole percent (rounded), or `None` when not measured.
    pub fn percent(&self) -> Option<u32> {
        if self.status == Status::NotMeasured || self.window_attempts == 0 {
            return None;
        }
        Some(((self.window_correct * 100 + self.window_attempts / 2) / self.window_attempts) as u32)
    }

    /// Exact comparison of the mastery fractions (`self < other`), measured topics only.
    fn lower_than(&self, other: &TopicMastery) -> std::cmp::Ordering {
        // a/b vs c/d  ->  a*d vs c*b
        (self.window_correct * other.window_attempts).cmp(&(other.window_correct * self.window_attempts))
    }
}

fn status_for(total: usize, window_attempts: usize, window_correct: usize) -> Status {
    if total < MEASURED_MIN_ATTEMPTS {
        Status::NotMeasured
    } else if total >= LOCKED_MIN_ATTEMPTS && window_correct * 100 >= LOCKED_PERCENT * window_attempts {
        Status::LockedIn
    } else {
        Status::Measured
    }
}

/// Mastery for each of `topic_ids` (in that order), including topics with no attempts.
pub fn compute(topic_ids: &[u64], attempts: &[TopicAttempt]) -> Vec<TopicMastery> {
    topic_ids
        .iter()
        .map(|&topic_id| {
            let mut mine: Vec<(usize, &TopicAttempt)> = attempts
                .iter()
                .enumerate()
                .filter(|(_, a)| a.topic_id == topic_id)
                .collect();
            mine.sort_by_key(|(i, a)| (a.at, *i));
            let total = mine.len();
            let window = &mine[total.saturating_sub(WINDOW)..];
            let correct = window.iter().filter(|(_, a)| a.correct).count();
            TopicMastery {
                topic_id,
                total_attempts: total,
                window_attempts: window.len(),
                window_correct: correct,
                status: status_for(total, window.len(), correct),
            }
        })
        .collect()
}

/// The topic to show as "Building now": lowest mastery among topics with at least 5 attempts.
/// Ties go to the topic that comes first in `mastery` (the caller passes topics in `sort_order`).
pub fn building_now(mastery: &[TopicMastery]) -> Option<u64> {
    let mut best: Option<&TopicMastery> = None;
    for m in mastery.iter().filter(|m| m.status != Status::NotMeasured) {
        best = match best {
            Some(b) if m.lower_than(b) != std::cmp::Ordering::Less => Some(b),
            _ => Some(m),
        };
    }
    best.map(|m| m.topic_id)
}

/// Measured topics from lowest to highest mastery; ties keep the input order.
pub fn weakest_first(mastery: &[TopicMastery]) -> Vec<&TopicMastery> {
    let mut v: Vec<&TopicMastery> = mastery.iter().filter(|m| m.status != Status::NotMeasured).collect();
    v.sort_by(|a, b| a.lower_than(b)); // stable
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `n` attempts in `topic`, the first `correct` of them right, with increasing time.
    fn run(topic_id: u64, correct: usize, n: usize, start: i64) -> Vec<TopicAttempt> {
        (0..n)
            .map(|i| TopicAttempt {
                topic_id,
                correct: i < correct,
                at: start + i as i64,
            })
            .collect()
    }

    fn one(attempts: &[TopicAttempt]) -> TopicMastery {
        compute(&[1], attempts)[0]
    }

    #[test]
    fn fewer_than_5_attempts_is_not_measured_and_has_no_percent() {
        let m = one(&run(1, 4, 4, 0));
        assert_eq!(m.status, Status::NotMeasured);
        assert_eq!(m.percent(), None);
        assert_eq!(one(&[]).percent(), None);
    }

    #[test]
    fn five_attempts_is_measured() {
        let m = one(&run(1, 0, 5, 0));
        assert_eq!(m.status, Status::Measured);
        assert_eq!(m.percent(), Some(0)); // a measured 0% is real
    }

    #[test]
    fn nine_attempts_at_100_percent_is_not_locked_in_but_ten_is() {
        assert_eq!(one(&run(1, 9, 9, 0)).status, Status::Measured);
        assert_eq!(one(&run(1, 10, 10, 0)).status, Status::LockedIn);
    }

    #[test]
    fn exactly_70_percent_locks_in_and_just_below_does_not() {
        assert_eq!(one(&run(1, 14, 20, 0)).status, Status::LockedIn); // 70.0%
        assert_eq!(one(&run(1, 13, 20, 0)).status, Status::Measured); // 65%
        assert_eq!(one(&run(1, 7, 10, 0)).status, Status::LockedIn); // 70%
        assert_eq!(one(&run(1, 9, 13, 0)).status, Status::Measured); // 69.2% (rounds to 69)
        assert_eq!(one(&run(1, 9, 13, 0)).percent(), Some(69));
    }

    #[test]
    fn only_the_last_20_attempts_count() {
        // 20 wrong long ago, then 20 right: mastery is 100%.
        let mut a = run(1, 0, 20, 0);
        a.extend(run(1, 20, 20, 1000));
        let m = one(&a);
        assert_eq!((m.window_attempts, m.window_correct, m.total_attempts), (20, 20, 40));
        assert_eq!(m.percent(), Some(100));
        assert_eq!(m.status, Status::LockedIn);
    }

    #[test]
    fn a_later_slump_can_unlock_a_locked_topic() {
        let mut a = run(1, 20, 20, 0);
        a.extend(run(1, 0, 10, 1000)); // window = last 10 right + 10 wrong = 50%
        assert_eq!(one(&a).status, Status::Measured);
    }

    #[test]
    fn unsorted_input_is_ordered_by_time() {
        let mut a = run(1, 0, 20, 0); // old and wrong
        a.extend(run(1, 20, 20, 1000)); // new and right
        a.reverse();
        assert_eq!(one(&a).percent(), Some(100));
    }

    #[test]
    fn other_topics_are_ignored() {
        let mut a = run(1, 5, 5, 0);
        a.extend(run(2, 0, 5, 0));
        let m = compute(&[1, 2], &a);
        assert_eq!(m[0].percent(), Some(100));
        assert_eq!(m[1].percent(), Some(0));
    }

    #[test]
    fn building_now_is_the_lowest_measured_topic() {
        let mut a = run(1, 5, 5, 0); // 100%
        a.extend(run(2, 2, 5, 0)); // 40%
        a.extend(run(3, 0, 4, 0)); // not measured: ignored even though 0%
        let m = compute(&[1, 2, 3], &a);
        assert_eq!(building_now(&m), Some(2));
    }

    #[test]
    fn building_now_is_none_when_nothing_is_measured() {
        let m = compute(&[1, 2], &run(1, 0, 4, 0));
        assert_eq!(building_now(&m), None);
    }

    #[test]
    fn ties_go_to_the_topic_listed_first() {
        let mut a = run(7, 3, 5, 0);
        a.extend(run(4, 3, 5, 0));
        assert_eq!(building_now(&compute(&[7, 4], &a)), Some(7));
        assert_eq!(building_now(&compute(&[4, 7], &a)), Some(4));
    }

    #[test]
    fn fractions_are_compared_exactly_not_after_rounding() {
        let mut a = run(1, 2, 3 + 2, 0); // 2/5 = 40%
        a.extend(run(2, 13, 33, 0)); // 13/20 in window? 33 attempts, window 20: first 13 correct are old
        // topic 2 window = attempts 13..33 = all wrong -> 0/20
        let m = compute(&[1, 2], &a);
        assert_eq!(building_now(&m), Some(2));
    }

    #[test]
    fn weakest_first_orders_measured_topics_and_skips_unmeasured() {
        let mut a = run(1, 5, 5, 0); // 100
        a.extend(run(2, 1, 5, 0)); // 20
        a.extend(run(3, 3, 5, 0)); // 60
        a.extend(run(4, 0, 2, 0)); // not measured
        let order: Vec<u64> = weakest_first(&compute(&[1, 2, 3, 4], &a))
            .iter()
            .map(|m| m.topic_id)
            .collect();
        assert_eq!(order, vec![2, 3, 1]);
    }
}
