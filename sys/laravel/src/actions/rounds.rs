//! Rounds, answers, the review queue, today's summary and the tower: database work around the pure
//! `learning::*` rules. Handlers call these; no learning rule is written here.
//!
//! Every function takes the student's id from the signed-in session (never from a request), and a
//! question's correct answer leaves this module only inside an [`AnswerResult`], after the answer
//! has been recorded.

use std::collections::{HashMap, HashSet};

use laravel::db;
use laravel::model::{create, update};
use laravel::time::Timestamp;
use serde::Serialize;

use crate::learning::boss::{self, BossInput, BossState, Mistake};
use crate::learning::mastery::{self, Status, TopicAttempt, TopicMastery};
use crate::learning::review::{self, ReviewOutcome};
use crate::learning::selection::{self, Candidate, Pick, RoundInput, Slot};
use crate::learning::trend::{self, TrendAttempt};
use crate::learning::{Day, streak};
use crate::models::{
    Attempt, AttemptMode, DailyProgress, Question, ReviewItem, Round, RoundMode, RoundQuestion, RoundSlot, Setting,
    Topic,
};
use crate::timezone::{day_of, today, today_day};

/// Questions asked in the last this-many answers are avoided when a round is chosen.
const RECENT_ANSWERS: usize = 20;
pub(crate) const DEFAULT_GOAL: i16 = 3;
/// A review round holds at most this many due items (the rest wait for the next one).
pub const MAX_REVIEW_ROUND: usize = 10;

pub(crate) fn timestamp_of(day: Day) -> Timestamp {
    Timestamp::from_second(day.start_unix_seconds()).expect("a day is inside the timestamp range")
}

pub(crate) fn now() -> Timestamp {
    laravel::now().timestamp()
}

pub(crate) fn date_text(day: Day) -> String {
    timestamp_of(day)
        .in_tz(crate::timezone::APP_TIMEZONE)
        .expect("Asia/Tokyo is in the bundled IANA database")
        .date()
        .to_string()
}

fn slot_of(slot: Slot) -> RoundSlot {
    match slot {
        Slot::Weak => RoundSlot::Weak,
        Slot::Review => RoundSlot::Review,
        Slot::Strong => RoundSlot::Strong,
        Slot::Filler => RoundSlot::Filler,
        Slot::Boss => RoundSlot::Boss,
    }
}

// ---------------------------------------------------------------- history

/// Everything one student has answered, with the topic of every question.
pub(crate) struct History {
    pub(crate) attempts: Vec<Attempt>,
    pub(crate) topic_of: HashMap<u64, u64>,
    pub(crate) topics: Vec<Topic>,
}

pub(crate) async fn history(user_id: u64) -> laravel::Result<History> {
    let attempts = Attempt::query()
        .filter(Attempt::user_id.eq(user_id))
        .order_by(Attempt::answered_at.asc())
        .order_by(Attempt::id.asc())
        .get()
        .await?;
    // Her own school questions count (they are real topic practice); other students' never appear.
    let topic_of = Question::query()
        .filter(Question::bank() | Question::owner_user_id.eq(user_id))
        .get()
        .await?
        .into_iter()
        .map(|q| (q.id, q.topic_id))
        .collect();
    let topics = Topic::query()
        .order_by(Topic::sort_order.asc())
        .order_by(Topic::id.asc())
        .get()
        .await?;
    Ok(History {
        attempts,
        topic_of,
        topics,
    })
}

impl History {
    fn topic_ids(&self) -> Vec<u64> {
        self.topics.iter().map(|t| t.id).collect()
    }

    fn mastery(&self) -> Vec<TopicMastery> {
        let attempts: Vec<TopicAttempt> = self
            .attempts
            .iter()
            .filter_map(|a| {
                Some(TopicAttempt {
                    topic_id: *self.topic_of.get(&a.question_id)?,
                    correct: a.is_correct,
                    at: a.answered_at.as_second(),
                })
            })
            .collect();
        mastery::compute(&self.topic_ids(), &attempts)
    }

    fn topic_name(&self, topic_id: u64) -> String {
        self.topics
            .iter()
            .find(|t| t.id == topic_id)
            .map(|t| t.name.clone())
            .unwrap_or_default()
    }
}

/// Open review items that are due today or earlier, most overdue first.
async fn due_items(user_id: u64, today: Day) -> laravel::Result<Vec<ReviewItem>> {
    ReviewItem::query()
        .filter(ReviewItem::user_id.eq(user_id))
        .filter(ReviewItem::open())
        .filter(ReviewItem::due_at.lt(timestamp_of(today.plus(1))))
        .order_by(ReviewItem::due_at.asc())
        .order_by(ReviewItem::id.asc())
        .get()
        .await
}

// ---------------------------------------------------------------- rounds

/// A question as the student sees it before answering: no correct answer, no explanation.
#[derive(Clone, Debug, Serialize)]
pub struct QuestionView {
    pub id: u64,
    pub position: i16,
    pub topic: String,
    pub stem: String,
    pub options: Vec<String>,
    pub answered: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct RoundView {
    pub round_id: u64,
    pub mode: RoundMode,
    pub total: usize,
    pub answered: usize,
    /// Right answers so far (so a resumed round still shows its score).
    pub correct: usize,
    pub questions: Vec<QuestionView>,
}

async fn view(round: &Round) -> laravel::Result<RoundView> {
    let slots = RoundQuestion::query()
        .filter(RoundQuestion::round_id.eq(round.id))
        .order_by(RoundQuestion::position.asc())
        .get()
        .await?;
    let ids: Vec<u64> = slots.iter().map(|s| s.question_id).collect();
    let questions: HashMap<u64, Question> = Question::query()
        .filter(Question::id.is_in(ids))
        .get()
        .await?
        .into_iter()
        .map(|q| (q.id, q))
        .collect();
    let topics: HashMap<u64, String> = Topic::query()
        .get()
        .await?
        .into_iter()
        .map(|t| (t.id, t.name))
        .collect();
    let attempts = Attempt::query().filter(Attempt::round_id.eq(round.id)).get().await?;
    let answered: HashSet<u64> = attempts.iter().map(|a| a.question_id).collect();
    let correct = attempts.iter().filter(|a| a.is_correct).count();

    let questions: Vec<QuestionView> = slots
        .iter()
        .filter_map(|s| {
            let q = questions.get(&s.question_id)?;
            Some(QuestionView {
                id: q.id,
                position: s.position,
                topic: topics.get(&q.topic_id).cloned().unwrap_or_default(),
                stem: q.stem.clone(),
                options: q.options.0.clone(),
                answered: answered.contains(&q.id),
            })
        })
        .collect();
    Ok(RoundView {
        round_id: round.id,
        mode: round.mode,
        total: questions.len(),
        answered: questions.iter().filter(|q| q.answered).count(),
        correct,
        questions,
    })
}

/// What a round is made of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// 3 weak + 1 review + 1 strong (the diagnostic is always this kind).
    Normal,
    /// Questions from one topic only.
    Drill(u64),
    /// Due review items only.
    Review,
}

/// Starts a round (or the diagnostic). An unfinished one of the same mode is resumed instead (whatever
/// kind was asked), so a reload returns to the same questions. `None` when there is nothing to ask:
/// no approved questions, none in the drilled topic, or nothing due for a review round.
pub async fn start(user_id: u64, mode: RoundMode, kind: Kind, seed: u64) -> laravel::Result<Option<RoundView>> {
    let open = Round::query()
        .filter(Round::user_id.eq(user_id))
        .filter(Round::mode.eq(mode))
        .filter(Round::completed_at.is_null())
        .order_by(Round::id.desc())
        .first()
        .await?;
    if let Some(round) = open {
        return Ok(Some(view(&round).await?));
    }

    let drilled = if let Kind::Drill(topic) = kind {
        Some(topic)
    } else {
        None
    };
    // Approved bank questions and her own school questions. The diagnostic is the bank only.
    let allowed = if mode == RoundMode::Diagnostic {
        Question::visible_to(user_id) & Question::bank()
    } else {
        Question::visible_to(user_id)
    };
    let candidates: Vec<Candidate> = Question::query()
        .filter(allowed)
        .get()
        .await?
        .into_iter()
        .filter(|q| drilled.is_none_or(|t| q.topic_id == t))
        .map(|q| Candidate {
            question_id: q.id,
            topic_id: q.topic_id,
            approved: true,
        })
        .collect();
    if candidates.is_empty() {
        return Ok(None);
    }

    let history = history(user_id).await?;
    let picks: Vec<Pick> = match mode {
        RoundMode::Round if kind == Kind::Review => {
            let usable: HashMap<u64, u64> = candidates.iter().map(|c| (c.question_id, c.topic_id)).collect();
            due_items(user_id, today_day())
                .await?
                .iter()
                .filter_map(|i| {
                    Some(Pick {
                        question_id: i.question_id,
                        topic_id: *usable.get(&i.question_id)?,
                        slot: Slot::Review,
                    })
                })
                .take(MAX_REVIEW_ROUND)
                .collect()
        }
        RoundMode::Round => {
            let today = today_day();
            let due: Vec<u64> = due_items(user_id, today).await?.iter().map(|i| i.question_id).collect();
            let recent: Vec<u64> = history
                .attempts
                .iter()
                .rev()
                .take(RECENT_ANSWERS)
                .map(|a| a.question_id)
                .collect();
            selection::select_round(&RoundInput {
                candidates: &candidates,
                mastery: &history.mastery(),
                due_reviews: &due,
                recent: &recent,
                seed,
            })
        }
        RoundMode::Diagnostic => selection::select_diagnostic(&history.topic_ids(), &candidates, seed).picks,
        // The boss round has its own entry point (`start_boss`).
        RoundMode::Boss => return Ok(None),
    };
    if picks.is_empty() {
        return Ok(None);
    }

    let round = db::transaction(async |_tx| {
        let round = create!(Round {
            user_id,
            mode,
            started_at: now()
        })
        .await?;
        for (position, pick) in picks.iter().enumerate() {
            create!(RoundQuestion {
                round_id: round.id,
                question_id: pick.question_id,
                position: position as i16,
                slot: slot_of(pick.slot),
            })
            .await?;
        }
        Ok(round)
    })
    .await?;
    Ok(Some(view(&round).await?))
}

// ---------------------------------------------------------------- answers

pub struct AnswerInput {
    pub round_id: u64,
    pub question_id: u64,
    pub chosen_index: i16,
    pub ms_taken: Option<i32>,
}

/// What the student gets back after answering: the first time the correct answer is revealed.
#[derive(Clone, Debug, Serialize)]
pub struct AnswerResult {
    pub is_correct: bool,
    pub chosen_index: i16,
    pub correct_index: i16,
    pub explanation: String,
    pub source_url: Option<String>,
    /// True when this question was already answered in the round (a resend): nothing new was recorded.
    pub repeated: bool,
    pub answered: usize,
    pub total: usize,
    pub round_complete: bool,
    /// For a finished boss round: 70 % or more right. `None` for every other round.
    pub cleared: Option<bool>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnswerError {
    /// No such round, or it belongs to someone else (the same answer, so ids cannot be probed).
    RoundNotFound,
    /// The question is not part of this round.
    NotInRound,
}

async fn counts(round_id: u64) -> laravel::Result<(usize, usize)> {
    let answered = Attempt::query().filter(Attempt::round_id.eq(round_id)).count().await?;
    let total = RoundQuestion::query()
        .filter(RoundQuestion::round_id.eq(round_id))
        .count()
        .await?;
    Ok((answered as usize, total as usize))
}

/// Applies the review rules for one recorded answer.
async fn update_review(
    user_id: u64,
    question_id: u64,
    mode: AttemptMode,
    correct: bool,
    today: Day,
) -> laravel::Result<()> {
    let open = ReviewItem::query()
        .filter(ReviewItem::user_id.eq(user_id))
        .filter(ReviewItem::question_id.eq(question_id))
        .filter(ReviewItem::open())
        .first()
        .await?;
    let due_now = |item: &ReviewItem| review::is_due(Day::from_unix_seconds(item.due_at.as_second()), today);
    let outcome = match (&open, mode) {
        (Some(item), AttemptMode::Review) => Some(review::on_review_answer(item.step as u8, correct, today)),
        // A boss answer counts as a review of an item that is due; an item not yet due is not
        // moved forward early (a wrong answer still resets it to step 1).
        (Some(item), AttemptMode::Boss) if due_now(item) => {
            Some(review::on_review_answer(item.step as u8, correct, today))
        }
        _ => review::on_round_answer(open.as_ref().map(|i| i.step as u8), correct, today),
    };
    match (outcome, open) {
        (Some(ReviewOutcome::Active { step, due_day }), Some(mut item)) => {
            update!(item {
                step: step as i16,
                due_at: timestamp_of(due_day),
            })
            .await?;
        }
        (Some(ReviewOutcome::Active { step, due_day }), None) => {
            create!(ReviewItem {
                user_id,
                question_id,
                step: step as i16,
                due_at: timestamp_of(due_day),
            })
            .await?;
        }
        (Some(ReviewOutcome::Graduated), Some(mut item)) => {
            update!(item {
                graduated_at: Some(now())
            })
            .await?;
        }
        _ => {}
    }
    Ok(())
}

async fn bump_progress(user_id: u64, questions: i32, correct: i32, rounds: i32) -> laravel::Result<()> {
    let day = today();
    let row = DailyProgress::query()
        .filter(DailyProgress::user_id.eq(user_id))
        .filter(DailyProgress::date.eq(day))
        .first()
        .await?;
    match row {
        Some(mut row) => {
            update!(row {
                questions_done += questions,
                correct_count += correct,
                rounds_done += rounds,
            })
            .await?;
        }
        None => {
            create!(DailyProgress {
                user_id,
                date: day,
                questions_done: questions,
                correct_count: correct,
                rounds_done: rounds,
            })
            .await?;
        }
    }
    Ok(())
}

/// Records one answer, all in one transaction: the attempt, the review queue, today's progress and
/// the round's completion. Answering the same question again in the same round changes nothing.
pub async fn answer(user_id: u64, input: AnswerInput) -> laravel::Result<Result<AnswerResult, AnswerError>> {
    db::transaction(async |_tx| {
        // Locking the round makes two simultaneous sends of one answer take turns.
        let Some(round) = Round::query()
            .filter(Round::id.eq(input.round_id))
            .filter(Round::user_id.eq(user_id))
            .lock_for_update()
            .first()
            .await?
        else {
            return Ok(Err(AnswerError::RoundNotFound));
        };
        let Some(slot) = RoundQuestion::query()
            .filter(RoundQuestion::round_id.eq(round.id))
            .filter(RoundQuestion::question_id.eq(input.question_id))
            .first()
            .await?
        else {
            return Ok(Err(AnswerError::NotInRound));
        };
        let question = Question::query()
            .filter(Question::id.eq(input.question_id))
            .first()
            .await?
            .expect("a round question points at an existing question");

        let result = |attempt: &Attempt,
                      repeated: bool,
                      answered: usize,
                      total: usize,
                      complete: bool,
                      cleared: Option<bool>| AnswerResult {
            is_correct: attempt.is_correct,
            chosen_index: attempt.chosen_index,
            correct_index: question.answer_index,
            explanation: question.explanation.clone(),
            source_url: question.source_url.clone(),
            repeated,
            answered,
            total,
            round_complete: complete,
            cleared,
        };

        let previous = Attempt::query()
            .filter(Attempt::round_id.eq(round.id))
            .filter(Attempt::question_id.eq(question.id))
            .first()
            .await?;
        if let Some(previous) = previous {
            let (answered, total) = counts(round.id).await?;
            let complete = round.completed_at.is_some();
            let cleared = boss_cleared(&round, complete).await?;
            return Ok(Ok(result(&previous, true, answered, total, complete, cleared)));
        }

        let mode = match (round.mode, slot.slot) {
            (RoundMode::Diagnostic, _) => AttemptMode::Diagnostic,
            (RoundMode::Boss, _) => AttemptMode::Boss,
            (RoundMode::Round, RoundSlot::Review) => AttemptMode::Review,
            (RoundMode::Round, _) => AttemptMode::Round,
        };
        let correct = input.chosen_index == question.answer_index;
        let attempt = create!(Attempt {
            user_id,
            question_id: question.id,
            chosen_index: input.chosen_index,
            is_correct: correct,
            mode,
            answered_at: now(),
            ms_taken: input.ms_taken,
            round_id: Some(round.id),
        })
        .await?;

        update_review(user_id, question.id, mode, correct, today_day()).await?;

        let (answered, total) = counts(round.id).await?;
        let complete = answered >= total;
        let round_for_result = round.clone();
        if complete {
            let mut round = round;
            update!(round {
                completed_at: Some(now())
            })
            .await?;
        }
        // Only a finished normal round counts toward the goal and the streak.
        let rounds = i32::from(complete && mode != AttemptMode::Diagnostic);
        bump_progress(user_id, 1, i32::from(correct), rounds).await?;

        let cleared = boss_cleared(&round_for_result, complete).await?;
        Ok(Ok(result(&attempt, false, answered, total, complete, cleared)))
    })
    .await
}

/// For a boss round that has just been finished: whether it was cleared (70 % or more right).
async fn boss_cleared(round: &Round, complete: bool) -> laravel::Result<Option<bool>> {
    if round.mode != RoundMode::Boss || !complete {
        return Ok(None);
    }
    let attempts = Attempt::query().filter(Attempt::round_id.eq(round.id)).get().await?;
    let correct = attempts.iter().filter(|a| a.is_correct).count();
    Ok(Some(boss::is_cleared(correct, attempts.len())))
}

// ---------------------------------------------------------------- boss round

/// Everything the boss round needs to know about one student on one day.
struct BossContext {
    state: BossState,
    picks: Option<Vec<Pick>>,
    open: Option<Round>,
    finished: Option<Round>,
}

fn day_of_timestamp(at: Timestamp) -> Day {
    Day::from_unix_seconds(at.as_second())
}

async fn boss_context(user_id: u64, history: &History, seed: u64) -> laravel::Result<BossContext> {
    let open = Round::query()
        .filter(Round::user_id.eq(user_id))
        .filter(Round::mode.eq(RoundMode::Boss))
        .filter(Round::completed_at.is_null())
        .order_by(Round::id.desc())
        .first()
        .await?;
    let finished = Round::query()
        .filter(Round::user_id.eq(user_id))
        .filter(Round::mode.eq(RoundMode::Boss))
        .filter(Round::completed_at.is_not_null())
        .order_by(Round::completed_at.desc())
        .first()
        .await?;

    let candidates: Vec<Candidate> = Question::query()
        .filter(Question::visible_to(user_id))
        .get()
        .await?
        .into_iter()
        .map(|q| Candidate {
            question_id: q.id,
            topic_id: q.topic_id,
            approved: true,
        })
        .collect();
    let mistakes: Vec<Mistake> = history
        .attempts
        .iter()
        .filter(|a| !a.is_correct)
        .filter_map(|a| {
            Some(Mistake {
                question_id: a.question_id,
                topic_id: *history.topic_of.get(&a.question_id)?,
                at: a.answered_at.as_second(),
            })
        })
        .collect();
    let open_reviews: Vec<u64> = ReviewItem::query()
        .filter(ReviewItem::user_id.eq(user_id))
        .filter(ReviewItem::open())
        .order_by(ReviewItem::due_at.asc())
        .order_by(ReviewItem::id.asc())
        .get()
        .await?
        .into_iter()
        .map(|i| i.question_id)
        .collect();

    let today = today_day();
    let picks = boss::select_boss(&BossInput {
        today,
        mistakes: &mistakes,
        open_reviews: &open_reviews,
        candidates: &candidates,
        mastery: &history.mastery(),
        seed,
    });
    let state = boss::state(
        today,
        open.as_ref().map(|r| day_of_timestamp(r.started_at)),
        finished.as_ref().and_then(|r| r.completed_at).map(day_of_timestamp),
        picks.is_some(),
    );
    Ok(BossContext {
        state,
        picks,
        open,
        finished,
    })
}

/// Why a boss round could not be started.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BossRefusal {
    /// Not Saturday or Sunday.
    Locked,
    /// This week's boss round is finished.
    Done,
    /// Fewer than 5 questions can be made from this week.
    NotEnough,
}

/// Starts this weekend's boss round, or resumes the unfinished one.
pub async fn start_boss(user_id: u64, seed: u64) -> laravel::Result<Result<RoundView, BossRefusal>> {
    let history = history(user_id).await?;
    let context = boss_context(user_id, &history, seed).await?;
    match context.state {
        BossState::Locked => Ok(Err(BossRefusal::Locked)),
        BossState::Done => Ok(Err(BossRefusal::Done)),
        BossState::NotEnough | BossState::Ready => {
            // A boss round left open from an earlier week is closed (its answers stay) so that a
            // new one can start.
            if let Some(mut stale) = context.open {
                let started = stale.started_at;
                update!(stale {
                    completed_at: Some(started)
                })
                .await?;
            }
            let Some(picks) = context.picks.filter(|_| context.state == BossState::Ready) else {
                return Ok(Err(BossRefusal::NotEnough));
            };
            let round = db::transaction(async |_tx| {
                let round = create!(Round {
                    user_id,
                    mode: RoundMode::Boss,
                    started_at: now()
                })
                .await?;
                for (position, pick) in picks.iter().enumerate() {
                    create!(RoundQuestion {
                        round_id: round.id,
                        question_id: pick.question_id,
                        position: position as i16,
                        slot: slot_of(pick.slot),
                    })
                    .await?;
                }
                Ok(round)
            })
            .await?;
            Ok(Ok(view(&round).await?))
        }
        BossState::InProgress => {
            let round = context.open.expect("an in-progress boss round exists");
            Ok(Ok(view(&round).await?))
        }
    }
}

/// The boss card on the Home screen.
#[derive(Clone, Debug, Serialize)]
pub struct BossToday {
    /// `locked` | `ready` | `in_progress` | `done` | `not_enough`
    pub state: &'static str,
    /// Questions in the round (ready: how many it would have).
    pub total: Option<usize>,
    pub answered: Option<usize>,
    /// For a finished round.
    pub correct: Option<usize>,
    pub cleared: Option<bool>,
}

async fn boss_today(user_id: u64, history: &History) -> laravel::Result<BossToday> {
    let context = boss_context(user_id, history, 0).await?;
    let mut card = BossToday {
        state: match context.state {
            BossState::Locked => "locked",
            BossState::Ready => "ready",
            BossState::InProgress => "in_progress",
            BossState::Done => "done",
            BossState::NotEnough => "not_enough",
        },
        total: None,
        answered: None,
        correct: None,
        cleared: None,
    };
    match context.state {
        BossState::Ready => card.total = context.picks.map(|p| p.len()),
        BossState::InProgress => {
            let round = context.open.expect("an in-progress boss round exists");
            let (answered, total) = counts(round.id).await?;
            card.total = Some(total);
            card.answered = Some(answered);
        }
        BossState::Done => {
            let round = context.finished.expect("a finished boss round exists");
            let attempts = Attempt::query().filter(Attempt::round_id.eq(round.id)).get().await?;
            let correct = attempts.iter().filter(|a| a.is_correct).count();
            card.total = Some(attempts.len());
            card.correct = Some(correct);
            card.cleared = Some(boss::is_cleared(correct, attempts.len()));
        }
        BossState::Locked | BossState::NotEnough => {}
    }
    Ok(card)
}

// ---------------------------------------------------------------- summaries

#[derive(Clone, Debug, Serialize)]
pub struct TopicLine {
    pub topic_id: u64,
    pub name: String,
    /// `None` while the topic has fewer than 5 answers (shown as "not measured", never 0%).
    pub percent: Option<u32>,
}

#[derive(Clone, Debug, Serialize)]
pub struct OpenRound {
    pub round_id: u64,
    pub answered: usize,
    pub total: usize,
}

#[derive(Clone, Debug, Serialize)]
pub struct Today {
    pub date: String,
    pub rounds_done: i32,
    pub goal: i16,
    pub streak_days: u32,
    pub done_today: bool,
    pub due_reviews: usize,
    pub weak_topics: Vec<TopicLine>,
    pub building_now: Option<TopicLine>,
    pub open_round: Option<OpenRound>,
    pub boss: BossToday,
    pub has_questions: bool,
    pub target_level: String,
    pub exam_date: Option<String>,
}

fn line(history: &History, m: &TopicMastery) -> TopicLine {
    TopicLine {
        topic_id: m.topic_id,
        name: history.topic_name(m.topic_id),
        percent: m.percent(),
    }
}

pub async fn today_summary(user_id: u64) -> laravel::Result<Today> {
    let history = history(user_id).await?;
    let mastery = history.mastery();
    let day = today();
    let today_day = today_day();

    let progress = DailyProgress::query()
        .filter(DailyProgress::user_id.eq(user_id))
        .get()
        .await?;
    let rounds_done = progress.iter().find(|p| p.date == day).map_or(0, |p| p.rounds_done);
    let active: Vec<Day> = progress
        .iter()
        .filter(|p| p.rounds_done > 0)
        .map(|p| day_of(p.date))
        .collect();
    let streak = streak::compute(&active, today_day);

    let setting = Setting::query().filter(Setting::user_id.eq(user_id)).first().await?;
    let goal = setting.as_ref().map_or(DEFAULT_GOAL, |s| s.daily_goal_rounds);

    let open = Round::query()
        .filter(Round::user_id.eq(user_id))
        .filter(Round::mode.eq(RoundMode::Round))
        .filter(Round::completed_at.is_null())
        .first()
        .await?;
    let open_round = match open {
        Some(round) => {
            let (answered, total) = counts(round.id).await?;
            Some(OpenRound {
                round_id: round.id,
                answered,
                total,
            })
        }
        None => None,
    };

    let weak_topics = mastery::weakest_first(&mastery)
        .into_iter()
        .take(3)
        .map(|m| line(&history, m))
        .collect();
    let building_now = mastery::building_now(&mastery)
        .and_then(|id| mastery.iter().find(|m| m.topic_id == id))
        .map(|m| line(&history, m));

    Ok(Today {
        date: date_text(today_day),
        rounds_done,
        goal,
        streak_days: streak.days,
        done_today: streak.done_today,
        due_reviews: due_items(user_id, today_day).await?.len(),
        weak_topics,
        building_now,
        open_round,
        boss: boss_today(user_id, &history).await?,
        has_questions: Question::query().filter(Question::visible_to(user_id)).exists().await?,
        target_level: setting.as_ref().map_or_else(String::new, |s| s.target_level.clone()),
        exam_date: setting.and_then(|s| s.exam_date).map(|d| d.to_string()),
    })
}

#[derive(Clone, Debug, Serialize)]
pub struct DueItem {
    pub question_id: u64,
    pub topic: String,
    pub stem: String,
    pub step: i16,
    pub due_date: String,
}

/// The review items due today or earlier. Questions only: no options, no answers.
pub async fn due_reviews(user_id: u64) -> laravel::Result<Vec<DueItem>> {
    let items = due_items(user_id, today_day()).await?;
    let ids: Vec<u64> = items.iter().map(|i| i.question_id).collect();
    let questions: HashMap<u64, Question> = Question::query()
        .filter(Question::id.is_in(ids))
        .filter(Question::visible_to(user_id))
        .get()
        .await?
        .into_iter()
        .map(|q| (q.id, q))
        .collect();
    let topics: HashMap<u64, String> = Topic::query()
        .get()
        .await?
        .into_iter()
        .map(|t| (t.id, t.name))
        .collect();
    Ok(items
        .iter()
        .filter_map(|i| {
            let q = questions.get(&i.question_id)?;
            Some(DueItem {
                question_id: q.id,
                topic: topics.get(&q.topic_id).cloned().unwrap_or_default(),
                stem: q.stem.clone(),
                step: i.step,
                due_date: date_text(Day::from_unix_seconds(i.due_at.as_second())),
            })
        })
        .collect())
}

#[derive(Clone, Debug, Serialize)]
pub struct ReviewLine {
    pub question_id: u64,
    pub topic: String,
    pub stem: String,
    /// 1..=4
    pub step: i16,
    pub due_date: String,
    pub is_due: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct ReviewOverview {
    pub due_count: usize,
    /// How many a "review now" round holds.
    pub round_size: usize,
    pub items: Vec<ReviewLine>,
}

/// Every open review item (due ones first), for the Review screen. Questions only: no answers.
pub async fn review_overview(user_id: u64) -> laravel::Result<ReviewOverview> {
    let today = today_day();
    let items = ReviewItem::query()
        .filter(ReviewItem::user_id.eq(user_id))
        .filter(ReviewItem::open())
        .order_by(ReviewItem::due_at.asc())
        .order_by(ReviewItem::id.asc())
        .get()
        .await?;
    let ids: Vec<u64> = items.iter().map(|i| i.question_id).collect();
    let questions: HashMap<u64, Question> = Question::query()
        .filter(Question::id.is_in(ids))
        .filter(Question::visible_to(user_id))
        .get()
        .await?
        .into_iter()
        .map(|q| (q.id, q))
        .collect();
    let topics: HashMap<u64, String> = Topic::query()
        .get()
        .await?
        .into_iter()
        .map(|t| (t.id, t.name))
        .collect();
    let lines: Vec<ReviewLine> = items
        .iter()
        .filter_map(|i| {
            let q = questions.get(&i.question_id)?;
            let due = Day::from_unix_seconds(i.due_at.as_second());
            Some(ReviewLine {
                question_id: q.id,
                topic: topics.get(&q.topic_id).cloned().unwrap_or_default(),
                stem: q.stem.clone(),
                step: i.step,
                due_date: date_text(due),
                is_due: review::is_due(due, today),
            })
        })
        .collect();
    let due_count = lines.iter().filter(|l| l.is_due).count();
    Ok(ReviewOverview {
        due_count,
        round_size: due_count.min(MAX_REVIEW_ROUND),
        items: lines,
    })
}

// ---------------------------------------------------------------- settings

pub const GOALS: [i16; 3] = [3, 5, 10];

#[derive(Clone, Debug, Serialize)]
pub struct Preferences {
    pub daily_goal_rounds: i16,
    pub target_level: String,
    pub exam_date: Option<String>,
}

pub async fn preferences(user_id: u64) -> laravel::Result<Preferences> {
    let setting = Setting::query().filter(Setting::user_id.eq(user_id)).first().await?;
    Ok(Preferences {
        daily_goal_rounds: setting.as_ref().map_or(DEFAULT_GOAL, |s| s.daily_goal_rounds),
        target_level: setting.as_ref().map_or_else(String::new, |s| s.target_level.clone()),
        exam_date: setting.and_then(|s| s.exam_date).map(|d| d.to_string()),
    })
}

pub async fn save_preferences(
    user_id: u64,
    goal: i16,
    target_level: String,
    exam_date: Option<laravel::time::civil::Date>,
) -> laravel::Result<()> {
    match Setting::query().filter(Setting::user_id.eq(user_id)).first().await? {
        Some(mut setting) => {
            update!(setting {
                daily_goal_rounds: goal,
                target_level: target_level,
                exam_date: exam_date,
            })
            .await?;
        }
        None => {
            create!(Setting {
                user_id,
                daily_goal_rounds: goal,
                target_level: target_level,
                exam_date: exam_date,
            })
            .await?;
        }
    }
    Ok(())
}

#[derive(Clone, Debug, Serialize)]
pub struct TowerTopic {
    pub topic_id: u64,
    pub name: String,
    /// `not_measured` | `measured` | `locked_in`
    pub status: &'static str,
    pub percent: Option<u32>,
    pub attempts: usize,
}

#[derive(Clone, Debug, Serialize)]
pub struct Week {
    pub first_date: String,
    pub last_date: String,
    pub attempts: usize,
    /// `None` for a week without answers (a gap, not 0%).
    pub percent: Option<u32>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Tower {
    pub topics: Vec<TowerTopic>,
    pub building_now: Option<u64>,
    pub locked_in: usize,
    pub weeks: Vec<Week>,
}

pub async fn tower(user_id: u64) -> laravel::Result<Tower> {
    let history = history(user_id).await?;
    let mastery = history.mastery();

    let topics: Vec<TowerTopic> = mastery
        .iter()
        .map(|m| TowerTopic {
            topic_id: m.topic_id,
            name: history.topic_name(m.topic_id),
            status: match m.status {
                Status::NotMeasured => "not_measured",
                Status::Measured => "measured",
                Status::LockedIn => "locked_in",
            },
            percent: m.percent(),
            attempts: m.total_attempts,
        })
        .collect();

    let attempts: Vec<TrendAttempt> = history
        .attempts
        .iter()
        .map(|a| TrendAttempt {
            at: a.answered_at.as_second(),
            correct: a.is_correct,
        })
        .collect();
    let weeks = trend::last_weeks(&attempts, today_day())
        .into_iter()
        .map(|w| Week {
            first_date: date_text(w.first_day),
            last_date: date_text(w.last_day),
            attempts: w.attempts,
            percent: w.percent(),
        })
        .collect();

    Ok(Tower {
        locked_in: mastery.iter().filter(|m| m.status == Status::LockedIn).count(),
        building_now: mastery::building_now(&mastery),
        topics,
        weeks,
    })
}
