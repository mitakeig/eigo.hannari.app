//! The weekly summary (Step 13): one week, Monday to Sunday (Asia/Tokyo), computed from the
//! answers. The student and the admin get the same value from the same function.
//!
//! It holds counts and topic names only: never a question, a choice, one wrong answer, a time of
//! day, a ranking or a comparison with other people. Pure like the rest of this module.

use std::collections::HashSet;

use serde::Serialize;

use super::boss::week_start;
use super::day::Day;
use super::mastery::{self, Status, TopicAttempt};
use super::streak;

/// How many weeks back the summary can be shown.
pub const WEEKS_BACK: i64 = 8;
const IMPROVED_MAX: usize = 2;
const WEAK_MAX: usize = 2;
/// A topic this close below the lock-in line is "almost there".
const ALMOST_FROM: u32 = 60;

#[derive(Clone, Copy, Debug)]
pub struct SummaryAttempt {
    pub topic_id: u64,
    pub correct: bool,
    /// Unix seconds (UTC).
    pub at: i64,
}

pub struct SummaryInput<'a> {
    /// Any day of the wanted week (it is moved to that week's Monday).
    pub week_of: Day,
    pub today: Day,
    /// All topics in `sort_order`, with their names.
    pub topics: &'a [(u64, String)],
    /// Every answer ever given (the week is cut out here).
    pub attempts: &'a [SummaryAttempt],
    /// Finished rounds per day, every day that has any.
    pub round_days: &'a [(Day, i64)],
    /// The daily goal in rounds.
    pub goal: i64,
    /// When each review item was graduated (Unix seconds).
    pub graduated_at: &'a [i64],
    /// Review items not graduated yet, today.
    pub open_reviews: usize,
    /// The week's finished boss round: (correct, total).
    pub boss: Option<(usize, usize)>,
    /// School-test questions she has kept.
    pub school_count: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct TopicLine {
    pub topic_id: u64,
    pub name: String,
    pub percent: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct NextStep {
    /// `start` | `almost` | `practice` | `keep_going`
    pub kind: &'static str,
    pub topic: Option<String>,
    pub percent: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WeeklySummary {
    /// The Monday and the Sunday of the week.
    pub first_day: Day,
    pub last_day: Day,
    pub is_current: bool,
    /// Days with at least one answer, out of 7.
    pub days_active: usize,
    pub rounds_done: i64,
    pub goal: i64,
    /// Days on which the daily goal was reached.
    pub goal_days: usize,
    pub questions: usize,
    pub correct: usize,
    pub percent: Option<u32>,
    /// This week's percent minus last week's, only when both weeks have answers.
    pub change: Option<i32>,
    pub streak_days: u32,
    pub improved: Vec<TopicLine>,
    pub weak: Vec<TopicLine>,
    pub locked_in: usize,
    pub not_measured: usize,
    pub graduated: usize,
    pub open_reviews: usize,
    pub boss: Option<(usize, usize)>,
    pub school_count: usize,
    pub next_step: NextStep,
    /// The Monday of the previous / next week that can be shown.
    pub prev_week: Option<Day>,
    pub next_week: Option<Day>,
}

fn percent(correct: usize, total: usize) -> Option<u32> {
    (total > 0).then(|| ((correct * 100 + total / 2) / total) as u32)
}

/// The Monday of the week to show: the requested one, or this week when it is in the future or
/// more than [`WEEKS_BACK`] weeks ago.
pub fn pick_week(requested: Option<Day>, today: Day) -> Day {
    let this = week_start(today);
    match requested.map(week_start) {
        Some(w) if w <= this && w >= this.minus(WEEKS_BACK * 7) => w,
        _ => this,
    }
}

pub fn summarize(input: &SummaryInput) -> WeeklySummary {
    let first = week_start(input.week_of);
    let last = first.plus(6);
    let this_week = week_start(input.today);
    let start_at = first.start_unix_seconds();
    let end_at = first.plus(7).start_unix_seconds();
    let in_week = |at: i64| (start_at..end_at).contains(&at);

    let mine: Vec<&SummaryAttempt> = input.attempts.iter().filter(|a| in_week(a.at)).collect();
    let questions = mine.len();
    let correct = mine.iter().filter(|a| a.correct).count();
    let days_active = mine
        .iter()
        .map(|a| Day::from_unix_seconds(a.at))
        .collect::<HashSet<_>>()
        .len();

    let before = input
        .attempts
        .iter()
        .filter(|a| (start_at - 7 * 86_400..start_at).contains(&a.at))
        .collect::<Vec<_>>();
    let change = match (
        percent(correct, questions),
        percent(before.iter().filter(|a| a.correct).count(), before.len()),
    ) {
        (Some(now), Some(then)) => Some(now as i32 - then as i32),
        _ => None,
    };

    let rounds_in_week = |d: &Day| (first..=last).contains(d);
    let rounds_done: i64 = input
        .round_days
        .iter()
        .filter(|(d, _)| rounds_in_week(d))
        .map(|(_, n)| n)
        .sum();
    let goal_days = input
        .round_days
        .iter()
        .filter(|(d, n)| rounds_in_week(d) && input.goal > 0 && *n >= input.goal)
        .count();

    let active: Vec<Day> = input
        .round_days
        .iter()
        .filter(|(_, n)| *n > 0)
        .map(|(d, _)| *d)
        .collect();
    let streak_days = streak::compute(&active, input.today.min(last)).days;

    // Topics: mastery as it stood at the start and at the end of the week.
    let ids: Vec<u64> = input.topics.iter().map(|(id, _)| *id).collect();
    let name_of = |id: u64| {
        input
            .topics
            .iter()
            .find(|(t, _)| *t == id)
            .map(|(_, n)| n.clone())
            .unwrap_or_default()
    };
    let upto = |limit: i64| -> Vec<mastery::TopicMastery> {
        let list: Vec<TopicAttempt> = input
            .attempts
            .iter()
            .filter(|a| a.at < limit)
            .map(|a| TopicAttempt {
                topic_id: a.topic_id,
                correct: a.correct,
                at: a.at,
            })
            .collect();
        mastery::compute(&ids, &list)
    };
    let at_start = upto(start_at);
    let at_end = upto(end_at);

    let mut improved: Vec<(i64, TopicLine)> = Vec::new();
    for (then, now) in at_start.iter().zip(&at_end) {
        if let (Some(before), Some(after)) = (then.percent(), now.percent())
            && after > before
        {
            improved.push((
                i64::from(after) - i64::from(before),
                TopicLine {
                    topic_id: now.topic_id,
                    name: name_of(now.topic_id),
                    percent: after,
                },
            ));
        }
    }
    improved.sort_by_key(|(gain, _)| std::cmp::Reverse(*gain)); // stable: ties keep topic order
    let improved: Vec<TopicLine> = improved.into_iter().take(IMPROVED_MAX).map(|(_, l)| l).collect();

    let line = |m: &mastery::TopicMastery| {
        m.percent().map(|p| TopicLine {
            topic_id: m.topic_id,
            name: name_of(m.topic_id),
            percent: p,
        })
    };
    let weak: Vec<TopicLine> = mastery::weakest_first(&at_end)
        .into_iter()
        .filter(|m| m.status == Status::Measured)
        .filter_map(line)
        .take(WEAK_MAX)
        .collect();
    let locked_in = at_end.iter().filter(|m| m.status == Status::LockedIn).count();
    let not_measured = at_end.iter().filter(|m| m.status == Status::NotMeasured).count();

    let next_step = if questions == 0 {
        NextStep {
            kind: "start",
            topic: None,
            percent: None,
        }
    } else if let Some(almost) = at_end
        .iter()
        .filter(|m| m.status == Status::Measured)
        .filter_map(|m| m.percent().map(|p| (p, m)))
        .filter(|(p, _)| (ALMOST_FROM..mastery::LOCKED_PERCENT as u32).contains(p))
        .max_by_key(|(p, m)| (*p, std::cmp::Reverse(m.topic_id)))
    {
        NextStep {
            kind: "almost",
            topic: Some(name_of(almost.1.topic_id)),
            percent: Some(almost.0),
        }
    } else if let Some(w) = weak.first() {
        NextStep {
            kind: "practice",
            topic: Some(w.name.clone()),
            percent: Some(w.percent),
        }
    } else {
        NextStep {
            kind: "keep_going",
            topic: None,
            percent: None,
        }
    };

    let oldest = this_week.minus(WEEKS_BACK * 7);
    WeeklySummary {
        first_day: first,
        last_day: last,
        is_current: first == this_week,
        days_active,
        rounds_done,
        goal: input.goal,
        goal_days,
        questions,
        correct,
        percent: percent(correct, questions),
        change,
        streak_days,
        improved,
        weak,
        locked_in,
        not_measured,
        graduated: input.graduated_at.iter().filter(|&&t| in_week(t)).count(),
        open_reviews: input.open_reviews,
        boss: input.boss,
        school_count: input.school_count,
        next_step,
        prev_week: (first > oldest).then(|| first.minus(7)),
        next_week: (first < this_week).then(|| first.plus(7)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MONDAY: Day = Day(20_801);
    const MONDAY_AT: i64 = 1_797_174_000;
    const TODAY: Day = Day(20_801 + 3); // Thursday

    fn topics() -> Vec<(u64, String)> {
        vec![(1, "Tenses".into()), (2, "Passive voice".into()), (3, "Gerunds".into())]
    }

    fn at(day: i64, hour: i64) -> i64 {
        MONDAY_AT + day * 86_400 + hour * 3_600
    }

    fn a(topic_id: u64, correct: bool, when: i64) -> SummaryAttempt {
        SummaryAttempt {
            topic_id,
            correct,
            at: when,
        }
    }

    fn run(attempts: &[SummaryAttempt], round_days: &[(Day, i64)]) -> WeeklySummary {
        summarize(&SummaryInput {
            week_of: TODAY,
            today: TODAY,
            topics: &topics(),
            attempts,
            round_days,
            goal: 3,
            graduated_at: &[],
            open_reviews: 0,
            boss: None,
            school_count: 0,
        })
    }

    #[test]
    fn an_empty_week_is_all_zero_and_asks_for_a_first_round() {
        let s = run(&[], &[]);
        assert_eq!((s.questions, s.days_active, s.rounds_done, s.goal_days), (0, 0, 0, 0));
        assert_eq!((s.percent, s.change, s.streak_days), (None, None, 0));
        assert!(s.improved.is_empty() && s.weak.is_empty());
        assert_eq!(s.not_measured, 3);
        assert_eq!(s.next_step.kind, "start");
        assert_eq!((s.first_day, s.last_day), (MONDAY, MONDAY.plus(6)));
        assert!(s.is_current);
    }

    #[test]
    fn the_week_runs_monday_midnight_to_sunday_midnight_in_tokyo() {
        let attempts = [
            a(1, true, at(0, 0) - 1),  // Sunday 23:59:59 of the week before
            a(1, true, at(0, 0)),      // Monday 00:00:00
            a(1, false, at(7, 0) - 1), // Sunday 23:59:59
            a(1, true, at(7, 0)),      // the next Monday
        ];
        let s = run(&attempts, &[]);
        assert_eq!((s.questions, s.correct), (2, 1));
        assert_eq!(s.percent, Some(50));
    }

    #[test]
    fn it_counts_days_opened_rounds_and_goal_days() {
        let attempts = [a(1, true, at(0, 9)), a(1, true, at(0, 20)), a(2, false, at(2, 8))];
        let rounds = [
            (MONDAY, 3),
            (MONDAY.plus(2), 1),
            (MONDAY.minus(1), 5),
            (MONDAY.plus(8), 5),
        ];
        let s = run(&attempts, &rounds);
        assert_eq!(s.days_active, 2);
        assert_eq!((s.rounds_done, s.goal_days), (4, 1));
    }

    #[test]
    fn the_percent_rounds_to_a_whole_number() {
        let attempts: Vec<_> = (0..3).map(|i| a(1, i < 2, at(1, 10))).collect(); // 2 of 3
        assert_eq!(run(&attempts, &[]).percent, Some(67));
    }

    #[test]
    fn the_change_needs_both_weeks_to_have_answers() {
        let last_week = [a(1, true, at(-3, 10)), a(1, false, at(-3, 11))]; // 50%
        let this_week = [
            a(1, true, at(1, 10)),
            a(1, true, at(1, 11)),
            a(1, true, at(1, 12)),
            a(1, false, at(1, 13)),
        ]; // 75%
        let both: Vec<_> = last_week.iter().chain(&this_week).copied().collect();
        assert_eq!(run(&both, &[]).change, Some(25));
        assert_eq!(run(&this_week, &[]).change, None, "last week is empty");
        assert_eq!(run(&last_week, &[]).change, None, "this week is empty");
    }

    /// `n` answers in a topic, the first `right` of them correct, one per hour from `start`.
    fn batch(topic: u64, right: usize, n: usize, day: i64, start_hour: i64) -> Vec<SummaryAttempt> {
        (0..n)
            .map(|i| a(topic, i < right, at(day, start_hour) + i as i64))
            .collect()
    }

    #[test]
    fn a_topic_with_fewer_than_five_answers_is_not_measured_and_never_listed() {
        let s = run(&batch(1, 0, 4, 1, 9), &[]);
        assert!(s.weak.is_empty() && s.improved.is_empty());
        assert_eq!(s.not_measured, 3);
        assert_eq!(s.next_step.kind, "keep_going");
    }

    #[test]
    fn weak_topics_are_the_measured_ones_with_the_lowest_percent_and_never_locked_in() {
        let mut attempts = batch(1, 2, 6, 1, 9); // 33%
        attempts.extend(batch(2, 3, 6, 1, 12)); // 50%
        attempts.extend(batch(3, 10, 10, 1, 15)); // 100%, locked in
        let s = run(&attempts, &[]);
        let names: Vec<_> = s.weak.iter().map(|l| l.name.as_str()).collect();
        assert_eq!(names, ["Tenses", "Passive voice"]);
        assert_eq!(s.locked_in, 1);
        assert_eq!(s.next_step.kind, "practice");
        assert_eq!(s.next_step.topic.as_deref(), Some("Tenses"));
    }

    #[test]
    fn improved_topics_are_the_biggest_gains_over_the_week_at_most_two() {
        // Before the week: topic 1 at 40%, topic 2 at 60%, topic 3 at 20% (five each).
        let mut attempts = batch(1, 2, 5, -10, 9);
        attempts.extend(batch(2, 3, 5, -10, 12));
        attempts.extend(batch(3, 1, 5, -10, 15));
        // This week: topic 1 gets 5 right (40% -> 70%), topic 2 gets 3 right (60% -> 75%),
        // topic 3 gets 4 right (20% -> 56%).
        attempts.extend(batch(1, 5, 5, 1, 9));
        attempts.extend(batch(2, 3, 3, 1, 12));
        attempts.extend(batch(3, 4, 4, 1, 15));
        let s = run(&attempts, &[]);
        let names: Vec<_> = s.improved.iter().map(|l| (l.name.as_str(), l.percent)).collect();
        assert_eq!(names, [("Gerunds", 56), ("Tenses", 70)]);
    }

    #[test]
    fn a_topic_with_no_baseline_is_not_called_improved() {
        let s = run(&batch(1, 5, 5, 1, 9), &[]);
        assert!(s.improved.is_empty());
    }

    #[test]
    fn a_topic_just_under_the_line_is_the_next_step() {
        let attempts = batch(1, 13, 20, 1, 9); // 65%
        let s = run(&attempts, &[]);
        assert_eq!(s.next_step.kind, "almost");
        assert_eq!(
            (s.next_step.topic.as_deref(), s.next_step.percent),
            (Some("Tenses"), Some(65))
        );
    }

    #[test]
    fn graduated_reviews_boss_and_school_questions_are_carried_through() {
        let s = summarize(&SummaryInput {
            week_of: TODAY,
            today: TODAY,
            topics: &topics(),
            attempts: &[],
            round_days: &[],
            goal: 3,
            graduated_at: &[at(1, 9), at(2, 9), at(-1, 9), at(8, 9)],
            open_reviews: 4,
            boss: Some((4, 5)),
            school_count: 2,
        });
        assert_eq!(
            (s.graduated, s.open_reviews, s.boss, s.school_count),
            (2, 4, Some((4, 5)), 2)
        );
    }

    #[test]
    fn the_streak_is_measured_at_the_end_of_the_shown_week() {
        let rounds = [(MONDAY, 1), (MONDAY.plus(1), 1), (MONDAY.plus(2), 1)];
        assert_eq!(run(&[], &rounds).streak_days, 3);
        // The week before: days to Sunday of that week, so the streak there was 0.
        let past = summarize(&SummaryInput {
            week_of: MONDAY.minus(3),
            today: TODAY,
            topics: &topics(),
            attempts: &[],
            round_days: &rounds,
            goal: 3,
            graduated_at: &[],
            open_reviews: 0,
            boss: None,
            school_count: 0,
        });
        assert_eq!((past.streak_days, past.is_current), (0, false));
    }

    #[test]
    fn only_the_last_eight_weeks_can_be_shown() {
        let this = MONDAY;
        assert_eq!(pick_week(None, TODAY), this);
        assert_eq!(pick_week(Some(this.minus(7)), TODAY), this.minus(7));
        assert_eq!(
            pick_week(Some(this.minus(7).plus(4)), TODAY),
            this.minus(7),
            "any day of the week"
        );
        assert_eq!(pick_week(Some(this.minus(56)), TODAY), this.minus(56));
        assert_eq!(pick_week(Some(this.minus(63)), TODAY), this, "too old");
        assert_eq!(pick_week(Some(this.plus(7)), TODAY), this, "the future");
        let s = run(&[], &[]);
        assert_eq!((s.prev_week, s.next_week), (Some(this.minus(7)), None));
        let oldest = summarize(&SummaryInput {
            week_of: this.minus(56),
            today: TODAY,
            topics: &topics(),
            attempts: &[],
            round_days: &[],
            goal: 3,
            graduated_at: &[],
            open_reviews: 0,
            boss: None,
            school_count: 0,
        });
        assert_eq!((oldest.prev_week, oldest.next_week), (None, Some(this.minus(49))));
    }
}
