//! The weekend boss round (Step 12).
//!
//! - Open on Saturday and Sunday (Asia/Tokyo), once a week (Monday to Sunday).
//! - 5 to 10 questions made from the week's mistakes: wrong answers since Monday, one question once,
//!   weakest topics first, newest first within a topic. Fewer than 5 mistakes are topped up to 5
//!   with the student's open review items; if that is still not 5, there is no boss this week.
//! - "Cleared" is 70 % or more right. It is a nicer message, never a penalty.
//!
//! Pure like the rest of this module: the day, the data and the random seed are arguments.

use std::collections::{HashMap, HashSet};

use super::day::Day;
use super::mastery::{self, TopicMastery};
use super::rng::Rng;
use super::selection::{Candidate, Pick, Slot};

pub const BOSS_MIN: usize = 5;
pub const BOSS_MAX: usize = 10;
pub const CLEAR_PERCENT: usize = 70;

/// Day of the week of a calendar day: 0 = Monday … 5 = Saturday, 6 = Sunday.
/// (1970-01-01, `Day(0)`, was a Thursday.)
pub fn weekday(day: Day) -> u8 {
    (day.0 + 3).rem_euclid(7) as u8
}

/// The Monday of the week that contains `day`.
pub fn week_start(day: Day) -> Day {
    day.minus(i64::from(weekday(day)))
}

/// The boss round can be started on Saturday and Sunday.
pub fn is_boss_day(today: Day) -> bool {
    weekday(today) >= 5
}

pub fn is_cleared(correct: usize, total: usize) -> bool {
    total > 0 && correct * 100 >= CLEAR_PERCENT * total
}

/// One wrong answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mistake {
    pub question_id: u64,
    pub topic_id: u64,
    /// When it was answered (Unix seconds, UTC).
    pub at: i64,
}

pub struct BossInput<'a> {
    pub today: Day,
    /// Every wrong answer the student has given (the week is cut out here).
    pub mistakes: &'a [Mistake],
    /// Question ids of her open (not graduated) review items, most urgent first.
    pub open_reviews: &'a [u64],
    /// The questions she may be given (approved, hers to see).
    pub candidates: &'a [Candidate],
    /// Mastery of all topics, in `sort_order`.
    pub mastery: &'a [TopicMastery],
    pub seed: u64,
}

/// The boss round's questions, or `None` when there are fewer than [`BOSS_MIN`] to ask.
pub fn select_boss(input: &BossInput) -> Option<Vec<Pick>> {
    let usable: HashMap<u64, u64> = input
        .candidates
        .iter()
        .filter(|c| c.approved)
        .map(|c| (c.question_id, c.topic_id))
        .collect();

    // The newest wrong answer of each usable question since Monday.
    let monday = week_start(input.today);
    let mut newest: HashMap<u64, i64> = HashMap::new();
    for m in input.mistakes {
        if Day::from_unix_seconds(m.at) >= monday && usable.contains_key(&m.question_id) {
            let at = newest.entry(m.question_id).or_insert(m.at);
            *at = (*at).max(m.at);
        }
    }

    // Weakest topics first (not measured next), then the newest mistake.
    let mut rank: HashMap<u64, usize> = HashMap::new();
    for (i, m) in mastery::weakest_first(input.mastery).iter().enumerate() {
        rank.insert(m.topic_id, i);
    }
    let unranked = rank.len();
    let mut mistakes: Vec<(u64, i64)> = newest.into_iter().collect();
    mistakes.sort_by_key(|&(question, at)| {
        let topic = usable[&question];
        (
            rank.get(&topic).copied().unwrap_or(unranked),
            std::cmp::Reverse(at),
            question,
        )
    });
    let mut chosen: Vec<u64> = mistakes.into_iter().map(|(q, _)| q).take(BOSS_MAX).collect();

    // Top up to the minimum from open review items.
    if chosen.len() < BOSS_MIN {
        let mut have: HashSet<u64> = chosen.iter().copied().collect();
        for &question in input.open_reviews {
            if chosen.len() >= BOSS_MIN {
                break;
            }
            if usable.contains_key(&question) && have.insert(question) {
                chosen.push(question);
            }
        }
    }
    if chosen.len() < BOSS_MIN {
        return None;
    }

    Rng::new(input.seed).shuffle(&mut chosen);
    Some(
        chosen
            .into_iter()
            .map(|question_id| Pick {
                question_id,
                topic_id: usable[&question_id],
                slot: Slot::Boss,
            })
            .collect(),
    )
}

/// What the Home screen shows for the boss round.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BossState {
    /// Not the weekend.
    Locked,
    /// Can be started now.
    Ready,
    /// Started this weekend and not finished.
    InProgress,
    /// Finished this week.
    Done,
    /// The weekend, but fewer than 5 questions can be made from this week.
    NotEnough,
}

/// `open_started`: the day an unfinished boss round was started (one from an earlier week is
/// ignored: it is stale). `last_finished`: the day the latest finished boss round was completed.
/// `enough`: whether [`select_boss`] would find at least 5 questions.
pub fn state(today: Day, open_started: Option<Day>, last_finished: Option<Day>, enough: bool) -> BossState {
    let this_week = week_start(today);
    if last_finished.is_some_and(|d| week_start(d) == this_week) {
        return BossState::Done;
    }
    if !is_boss_day(today) {
        return BossState::Locked;
    }
    if open_started.is_some_and(|d| week_start(d) == this_week) {
        return BossState::InProgress;
    }
    if enough { BossState::Ready } else { BossState::NotEnough }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::learning::mastery::{TopicAttempt, compute};

    /// Monday 2026-12-14 (the same day 0 as the other tests: 1_797_174_000 = 00:00 JST).
    const MONDAY: Day = Day(20_801);
    const MONDAY_SECONDS: i64 = 1_797_174_000;

    fn saturday() -> Day {
        MONDAY.plus(5)
    }

    fn cand(id: u64, topic: u64) -> Candidate {
        Candidate {
            question_id: id,
            topic_id: topic,
            approved: true,
        }
    }

    fn mistake(question: u64, topic: u64, day_offset: i64, hour: i64) -> Mistake {
        Mistake {
            question_id: question,
            topic_id: topic,
            at: MONDAY_SECONDS + day_offset * 86_400 + hour * 3_600,
        }
    }

    fn ids(picks: &[Pick]) -> Vec<u64> {
        let mut ids: Vec<u64> = picks.iter().map(|p| p.question_id).collect();
        ids.sort_unstable();
        ids
    }

    fn run(candidates: &[Candidate], mistakes: &[Mistake], reviews: &[u64]) -> Option<Vec<Pick>> {
        select_boss(&BossInput {
            today: saturday(),
            mistakes,
            open_reviews: reviews,
            candidates,
            mastery: &compute(&[1, 2, 3], &[]),
            seed: 7,
        })
    }

    fn bank(n: u64) -> Vec<Candidate> {
        (1..=n).map(|id| cand(id, 1 + id % 3)).collect()
    }

    #[test]
    fn the_week_runs_monday_to_sunday() {
        assert_eq!(weekday(MONDAY), 0);
        assert_eq!(weekday(MONDAY.plus(5)), 5);
        assert_eq!(weekday(MONDAY.plus(6)), 6);
        assert_eq!(weekday(MONDAY.plus(7)), 0);
        assert_eq!(weekday(Day(0)), 3, "1970-01-01 was a Thursday");
        assert_eq!(week_start(MONDAY.plus(6)), MONDAY);
        assert_eq!(week_start(MONDAY.minus(1)), MONDAY.minus(7));
    }

    #[test]
    fn the_boss_is_open_on_saturday_and_sunday_only() {
        let open: Vec<bool> = (0..7).map(|d| is_boss_day(MONDAY.plus(d))).collect();
        assert_eq!(open, [false, false, false, false, false, true, true]);
    }

    #[test]
    fn midnight_in_tokyo_switches_friday_to_saturday() {
        let friday_last_second = MONDAY_SECONDS + 5 * 86_400 - 1;
        assert!(!is_boss_day(Day::from_unix_seconds(friday_last_second)));
        assert!(is_boss_day(Day::from_unix_seconds(friday_last_second + 1)));
    }

    #[test]
    fn cleared_means_70_percent_or_more() {
        assert!(is_cleared(7, 10));
        assert!(is_cleared(4, 5));
        assert!(!is_cleared(3, 5));
        assert!(!is_cleared(6, 10));
        assert!(!is_cleared(0, 0));
    }

    #[test]
    fn it_has_a_question_count_boundary_of_five_to_ten() {
        for (mistakes, expected) in [(4, None), (5, Some(5)), (10, Some(10)), (11, Some(10))] {
            let list: Vec<Mistake> = (1..=mistakes).map(|q| mistake(q, 1 + q % 3, 1, 10)).collect();
            let picks = run(&bank(20), &list, &[]);
            assert_eq!(picks.map(|p| p.len()), expected, "{mistakes} mistakes");
        }
    }

    #[test]
    fn a_question_missed_twice_is_asked_once_and_no_question_repeats() {
        let list = vec![
            mistake(1, 1, 1, 9),
            mistake(1, 1, 2, 9),
            mistake(2, 2, 2, 9),
            mistake(3, 3, 2, 9),
            mistake(4, 1, 2, 9),
            mistake(5, 2, 2, 9),
        ];
        let picks = run(&bank(20), &list, &[]).unwrap();
        assert_eq!(ids(&picks), vec![1, 2, 3, 4, 5]);
        assert!(picks.iter().all(|p| p.slot == Slot::Boss));
    }

    #[test]
    fn mistakes_before_monday_are_not_this_weeks() {
        let mut list: Vec<Mistake> = (1..=4).map(|q| mistake(q, 1, 1, 9)).collect();
        list.push(mistake(5, 1, -1, 23)); // Sunday night, the week before
        assert!(run(&bank(20), &list, &[]).is_none());
    }

    #[test]
    fn the_boss_holds_only_questions_she_may_be_given() {
        let list: Vec<Mistake> = (1..=6).map(|q| mistake(q, 1, 1, 9)).collect();
        // Question 3 is not a candidate (retired, or someone else's).
        let candidates: Vec<Candidate> = bank(6).into_iter().filter(|c| c.question_id != 3).collect();
        let picks = run(&candidates, &list, &[]).unwrap();
        assert_eq!(ids(&picks), vec![1, 2, 4, 5, 6]);
        let unapproved = vec![Candidate {
            approved: false,
            ..cand(1, 1)
        }];
        assert!(run(&unapproved, &[mistake(1, 1, 1, 9)], &[]).is_none());
    }

    #[test]
    fn weak_topics_come_first_when_there_are_more_than_ten() {
        // Topic 1 is weak (0 of 5), topic 2 strong (5 of 5); 12 mistakes, 6 in each.
        let attempts: Vec<TopicAttempt> = (0..5)
            .map(|i| TopicAttempt {
                topic_id: 1,
                correct: false,
                at: i,
            })
            .chain((0..5).map(|i| TopicAttempt {
                topic_id: 2,
                correct: true,
                at: i,
            }))
            .collect();
        let candidates: Vec<Candidate> = (1..=12).map(|id| cand(id, if id <= 6 { 2 } else { 1 })).collect();
        let list: Vec<Mistake> = (1..=12).map(|q| mistake(q, if q <= 6 { 2 } else { 1 }, 1, 9)).collect();
        let picks = select_boss(&BossInput {
            today: saturday(),
            mistakes: &list,
            open_reviews: &[],
            candidates: &candidates,
            mastery: &compute(&[1, 2], &attempts),
            seed: 1,
        })
        .unwrap();
        assert_eq!(picks.len(), 10);
        // All six weak-topic questions (7..=12) are in; four of the strong topic fill the rest.
        assert!((7..=12).all(|q| picks.iter().any(|p| p.question_id == q)));
    }

    #[test]
    fn the_newest_mistakes_come_first_within_a_topic() {
        let candidates: Vec<Candidate> = (1..=12).map(|id| cand(id, 1)).collect();
        // Question n was missed n hours after Monday 10:00: the 10 newest are 3..=12.
        let list: Vec<Mistake> = (1..=12).map(|q| mistake(q, 1, 1, q as i64)).collect();
        let picks = select_boss(&BossInput {
            today: saturday(),
            mistakes: &list,
            open_reviews: &[],
            candidates: &candidates,
            mastery: &compute(&[1], &[]),
            seed: 1,
        })
        .unwrap();
        assert_eq!(ids(&picks), (3..=12).collect::<Vec<u64>>());
    }

    #[test]
    fn a_short_week_is_topped_up_to_five_with_open_reviews() {
        let list = vec![mistake(1, 1, 1, 9), mistake(2, 2, 1, 9)];
        let picks = run(&bank(20), &list, &[2, 10, 11, 12, 13]).unwrap();
        assert_eq!(ids(&picks), vec![1, 2, 10, 11, 12], "tops up to five, not more");
        // Not enough even with reviews.
        assert!(run(&bank(20), &list, &[10]).is_none());
        // A review of a question she may not see is skipped.
        assert!(run(&bank(9), &list, &[10, 11, 12]).is_none());
    }

    #[test]
    fn the_same_seed_gives_the_same_order() {
        let list: Vec<Mistake> = (1..=8).map(|q| mistake(q, 1 + q % 3, 1, 9)).collect();
        let order = |seed| {
            select_boss(&BossInput {
                today: saturday(),
                mistakes: &list,
                open_reviews: &[],
                candidates: &bank(20),
                mastery: &compute(&[1, 2, 3], &[]),
                seed,
            })
            .unwrap()
            .iter()
            .map(|p| p.question_id)
            .collect::<Vec<_>>()
        };
        assert_eq!(order(5), order(5));
        assert_ne!(order(5), order(6));
    }

    #[test]
    fn the_state_follows_the_day_and_the_week() {
        let ready = |d: Day| state(d, None, None, true);
        assert_eq!(ready(MONDAY.plus(4)), BossState::Locked);
        assert_eq!(ready(saturday()), BossState::Ready);
        assert_eq!(ready(MONDAY.plus(6)), BossState::Ready);
        assert_eq!(state(saturday(), None, None, false), BossState::NotEnough);
        assert_eq!(state(MONDAY.plus(2), None, None, false), BossState::Locked);
        // Started on Saturday: still in progress on Sunday.
        assert_eq!(
            state(MONDAY.plus(6), Some(saturday()), None, true),
            BossState::InProgress
        );
        // Finished on Saturday: done for the week, also on Sunday.
        assert_eq!(state(MONDAY.plus(6), None, Some(saturday()), true), BossState::Done);
        // Next Monday it is locked again (and a new boss comes the following Saturday).
        assert_eq!(state(MONDAY.plus(7), None, Some(saturday()), true), BossState::Locked);
        assert_eq!(state(MONDAY.plus(12), None, Some(saturday()), true), BossState::Ready);
    }

    #[test]
    fn an_unfinished_boss_from_an_earlier_week_is_stale() {
        // Started last Sunday, not finished: this Saturday it is Ready, not InProgress.
        assert_eq!(state(saturday(), Some(MONDAY.minus(1)), None, true), BossState::Ready);
        assert_eq!(
            state(saturday(), Some(MONDAY.minus(1)), None, false),
            BossState::NotEnough
        );
    }
}
