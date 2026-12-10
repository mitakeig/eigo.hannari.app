//! Spaced review (spec §6).
//!
//! - Steps 1..=4 with intervals `[1, 3, 7, 14]` days.
//! - Correct in review: next step; correct at step 4: graduated.
//! - Wrong at any time: back to step 1, due tomorrow.
//! - A wrong answer in a normal round creates a review item if none exists (and resets it if one does).
//!
//! Due dates are Asia/Tokyo calendar days: an item is due on or after its `due_day`.

use super::day::Day;

/// Days until the next review after reaching step 1, 2, 3, 4.
pub const INTERVALS_DAYS: [i64; 4] = [1, 3, 7, 14];
pub const LAST_STEP: u8 = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReviewOutcome {
    /// Keep (or create) the review item at this step, due on this day.
    Active { step: u8, due_day: Day },
    /// The item is finished; set `graduated_at`.
    Graduated,
}

fn active(step: u8, today: Day) -> ReviewOutcome {
    ReviewOutcome::Active {
        step,
        due_day: today.plus(INTERVALS_DAYS[(step - 1) as usize]),
    }
}

/// The answer was given in review mode, for an item at `step` (1..=4).
pub fn on_review_answer(step: u8, correct: bool, today: Day) -> ReviewOutcome {
    if !correct {
        return active(1, today);
    }
    if step >= LAST_STEP {
        ReviewOutcome::Graduated
    } else {
        active(step.max(1) + 1, today)
    }
}

/// The answer was given in a normal round (or diagnostic). `open_step` is the step of the
/// question's open review item, if there is one. Returns `None` when nothing changes.
pub fn on_round_answer(open_step: Option<u8>, correct: bool, today: Day) -> Option<ReviewOutcome> {
    let _ = open_step; // a wrong answer creates or resets to step 1 either way
    if correct { None } else { Some(active(1, today)) }
}

/// Whether an item with this due day appears in today's review.
pub fn is_due(due_day: Day, today: Day) -> bool {
    due_day <= today
}

#[cfg(test)]
mod tests {
    use super::*;

    const TODAY: Day = Day(20_000);

    fn due(step: u8, days: i64) -> ReviewOutcome {
        ReviewOutcome::Active {
            step,
            due_day: TODAY.plus(days),
        }
    }

    #[test]
    fn the_intervals_are_1_3_7_14() {
        assert_eq!(INTERVALS_DAYS, [1, 3, 7, 14]);
    }

    #[test]
    fn correct_in_review_moves_to_the_next_step_with_its_interval() {
        assert_eq!(on_review_answer(1, true, TODAY), due(2, 3));
        assert_eq!(on_review_answer(2, true, TODAY), due(3, 7));
        assert_eq!(on_review_answer(3, true, TODAY), due(4, 14));
    }

    #[test]
    fn correct_at_step_4_graduates() {
        assert_eq!(on_review_answer(4, true, TODAY), ReviewOutcome::Graduated);
    }

    #[test]
    fn wrong_in_review_resets_to_step_1_due_tomorrow_from_any_step() {
        for step in 1..=4 {
            assert_eq!(on_review_answer(step, false, TODAY), due(1, 1));
        }
    }

    #[test]
    fn wrong_in_a_round_creates_an_item_at_step_1_due_tomorrow() {
        assert_eq!(on_round_answer(None, false, TODAY), Some(due(1, 1)));
    }

    #[test]
    fn wrong_in_a_round_resets_an_existing_item_to_step_1() {
        assert_eq!(on_round_answer(Some(3), false, TODAY), Some(due(1, 1)));
    }

    #[test]
    fn correct_in_a_round_changes_nothing() {
        assert_eq!(on_round_answer(None, true, TODAY), None);
        assert_eq!(on_round_answer(Some(2), true, TODAY), None);
    }

    #[test]
    fn an_item_is_due_on_its_due_day_and_after_but_not_before() {
        assert!(!is_due(TODAY.plus(1), TODAY));
        assert!(is_due(TODAY, TODAY));
        assert!(is_due(TODAY.minus(5), TODAY));
    }

    #[test]
    fn due_is_by_tokyo_calendar_day_across_midnight() {
        // Answered at 23:59 JST and at 00:01 JST the next day: "tomorrow" is a different calendar day.
        let late = Day::from_unix_seconds(Day(20_000).start_unix_seconds() + 23 * 3600 + 59 * 60);
        let early = Day::from_unix_seconds(Day(20_001).start_unix_seconds() + 60);
        let ReviewOutcome::Active { due_day: d1, .. } = on_review_answer(1, false, late) else {
            panic!()
        };
        let ReviewOutcome::Active { due_day: d2, .. } = on_review_answer(1, false, early) else {
            panic!()
        };
        assert_eq!(d1, Day(20_001));
        assert_eq!(d2, Day(20_002));
        // Due at 00:01 on the 20_001st day, as soon as the Tokyo day starts.
        assert!(is_due(d1, early));
    }
}
