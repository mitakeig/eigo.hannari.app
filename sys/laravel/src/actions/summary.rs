//! The weekly summary (Step 13): reads one student's answers and hands them to
//! `learning::summary`. Nothing is stored; every call computes from `attempts`.
//!
//! The student's page and the admin's page both call [`weekly`] for the same student, so they
//! show the same numbers. The result holds counts and topic names only.

use serde::Serialize;

use super::rounds::{DEFAULT_GOAL, date_text, history};
use crate::learning::day::Day;
use crate::learning::summary::{self, NextStep, SummaryAttempt, SummaryInput, TopicLine, WeeklySummary};
use crate::models::{
    AttemptMode, DailyProgress, Question, QuestionSource, QuestionStatus, ReviewItem, Round, RoundMode, Setting,
};
use crate::timezone::{day_of, today_day};

#[derive(Clone, Debug, Serialize)]
pub struct Boss {
    pub correct: usize,
    pub total: usize,
}

/// What both screens show. Dates are `YYYY-MM-DD` (Asia/Tokyo).
#[derive(Clone, Debug, Serialize)]
pub struct WeekView {
    pub first_date: String,
    pub last_date: String,
    pub is_current: bool,
    pub days_active: usize,
    pub rounds_done: i64,
    pub goal: i64,
    pub goal_days: usize,
    pub questions: usize,
    pub correct: usize,
    pub percent: Option<u32>,
    pub change: Option<i32>,
    pub streak_days: u32,
    pub improved: Vec<TopicLine>,
    pub weak: Vec<TopicLine>,
    pub locked_in: usize,
    pub not_measured: usize,
    pub graduated: usize,
    pub open_reviews: usize,
    pub boss: Option<Boss>,
    pub school_count: usize,
    pub next_step: NextStep,
    pub prev_week: Option<String>,
    pub next_week: Option<String>,
}

fn view(s: WeeklySummary) -> WeekView {
    WeekView {
        first_date: date_text(s.first_day),
        last_date: date_text(s.last_day),
        is_current: s.is_current,
        days_active: s.days_active,
        rounds_done: s.rounds_done,
        goal: s.goal,
        goal_days: s.goal_days,
        questions: s.questions,
        correct: s.correct,
        percent: s.percent,
        change: s.change,
        streak_days: s.streak_days,
        improved: s.improved,
        weak: s.weak,
        locked_in: s.locked_in,
        not_measured: s.not_measured,
        graduated: s.graduated,
        open_reviews: s.open_reviews,
        boss: s.boss.map(|(correct, total)| Boss { correct, total }),
        school_count: s.school_count,
        next_step: s.next_step,
        prev_week: s.prev_week.map(date_text),
        next_week: s.next_week.map(date_text),
    }
}

/// `week`: any `YYYY-MM-DD` inside the wanted week (anything else shows this week).
pub async fn weekly(user_id: u64, week: Option<&str>) -> laravel::Result<WeekView> {
    let today = today_day();
    let requested = week
        .and_then(|w| w.parse::<laravel::time::civil::Date>().ok())
        .map(day_of);
    let first = summary::pick_week(requested, today);

    let history = history(user_id).await?;
    let attempts: Vec<SummaryAttempt> = history
        .attempts
        .iter()
        .filter_map(|a| {
            Some(SummaryAttempt {
                topic_id: *history.topic_of.get(&a.question_id)?,
                correct: a.is_correct,
                at: a.answered_at.as_second(),
            })
        })
        .collect();
    let topics: Vec<(u64, String)> = history.topics.iter().map(|t| (t.id, t.name.clone())).collect();

    let round_days: Vec<(Day, i64)> = DailyProgress::query()
        .filter(DailyProgress::user_id.eq(user_id))
        .get()
        .await?
        .into_iter()
        .map(|p| (day_of(p.date), i64::from(p.rounds_done)))
        .collect();
    let goal = Setting::query()
        .filter(Setting::user_id.eq(user_id))
        .first()
        .await?
        .map_or(DEFAULT_GOAL, |s| s.daily_goal_rounds);

    let items = ReviewItem::query()
        .filter(ReviewItem::user_id.eq(user_id))
        .get()
        .await?;
    let graduated_at: Vec<i64> = items
        .iter()
        .filter_map(|i| i.graduated_at.map(|t| t.as_second()))
        .collect();
    let open_reviews = items.iter().filter(|i| i.graduated_at.is_none()).count();

    // The boss round finished in the shown week, as a score only.
    let (start, end) = (first.start_unix_seconds(), first.plus(7).start_unix_seconds());
    let boss_round = Round::query()
        .filter(Round::user_id.eq(user_id))
        .filter(Round::mode.eq(RoundMode::Boss))
        .filter(Round::completed_at.is_not_null())
        .get()
        .await?
        .into_iter()
        .find(|r| r.completed_at.is_some_and(|t| (start..end).contains(&t.as_second())));
    let boss = boss_round.map(|r| {
        let mine: Vec<_> = history
            .attempts
            .iter()
            .filter(|a| a.mode == AttemptMode::Boss && a.round_id == Some(r.id))
            .collect();
        (mine.iter().filter(|a| a.is_correct).count(), mine.len())
    });

    let school_count = Question::query()
        .filter(Question::source.eq(QuestionSource::School))
        .filter(Question::owner_user_id.eq(user_id))
        .filter(Question::status.eq(QuestionStatus::Approved))
        .count()
        .await? as usize;

    Ok(view(summary::summarize(&SummaryInput {
        week_of: first,
        today,
        topics: &topics,
        attempts: &attempts,
        round_days: &round_days,
        goal: i64::from(goal),
        graduated_at: &graduated_at,
        open_reviews,
        boss,
        school_count,
    })))
}
