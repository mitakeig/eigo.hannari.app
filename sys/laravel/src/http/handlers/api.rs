//! JSON endpoints for the student (D-1: pages are Inertia, actions are JSON). They live in
//! `routes/web.rs` under `/api` because only the `web` group has a session and CSRF protection.
//!
//! The student is always the signed-in user. No id of a user is read from a path, query or body.

use laravel::auth::Authenticated;
use laravel::prelude::*;
use laravel::validation::invalid;
use serde::Serialize;
use serde_json::{Value, json};

use crate::actions::rounds::{self, AnswerError, AnswerInput, BossRefusal, Kind};
use crate::models::{RoundMode, User};

/// A seed for choosing questions: the clock and the student, so it differs between rounds.
fn seed(user: &User) -> u64 {
    (laravel::now().timestamp().as_millisecond() as u64) ^ user.id.rotate_left(32)
}

fn json_of<T: Serialize>(value: &T) -> Json<Value> {
    Json(serde_json::to_value(value).expect("summaries serialize"))
}

pub async fn today(user: Authenticated<User>) -> laravel::Result<Json<Value>> {
    Ok(json_of(&rounds::today_summary(user.id).await?))
}

pub async fn tower(user: Authenticated<User>) -> laravel::Result<Json<Value>> {
    Ok(json_of(&rounds::tower(user.id).await?))
}

pub async fn review_due(user: Authenticated<User>) -> laravel::Result<Json<Value>> {
    let items = rounds::due_reviews(user.id).await?;
    Ok(Json(json!({ "count": items.len(), "items": items })))
}

async fn start(user: &User, mode: RoundMode, kind: Kind, none_message: &'static str) -> laravel::Result<Json<Value>> {
    match rounds::start(user.id, mode, kind, seed(user)).await? {
        Some(round) => Ok(json_of(&round)),
        None => laravel::abort!(409, "{none_message}"),
    }
}

#[laravel::input]
#[validate(anyone)]
pub struct StartForm {
    /// `normal` (default), `drill` (needs `topic_id`), `review` (due items only) or `boss` (the weekend boss round).
    kind: Option<String>,
    topic_id: Option<u64>,
}

/// Starts a round of 5, or resumes the unfinished one. Questions only: no correct answers.
pub async fn start_round(user: Authenticated<User>, Valid(form): Valid<StartForm>) -> laravel::Result<Json<Value>> {
    match form.kind.as_deref().unwrap_or("normal") {
        "normal" => {
            start(
                &user,
                RoundMode::Round,
                Kind::Normal,
                "There are no approved questions yet.",
            )
            .await
        }
        "drill" => {
            let Some(topic) = form.topic_id else {
                invalid!(topic_id => "Choose a topic to drill.");
            };
            start(
                &user,
                RoundMode::Round,
                Kind::Drill(topic),
                "There are no questions in that topic yet.",
            )
            .await
        }
        "review" => start(&user, RoundMode::Round, Kind::Review, "Nothing is due for review.").await,
        "boss" => match rounds::start_boss(user.id, seed(&user)).await? {
            Ok(round) => Ok(json_of(&round)),
            Err(BossRefusal::Locked) => laravel::abort!(409, "The boss round opens on Saturday."),
            Err(BossRefusal::Done) => laravel::abort!(409, "You already finished this week's boss round."),
            Err(BossRefusal::NotEnough) => {
                laravel::abort!(409, "There are not enough mistakes from this week yet.")
            }
        },
        _ => invalid!(kind => "The kind must be normal, drill, review or boss."),
    }
}

/// Starts the 30-question diagnostic, or resumes the unfinished one.
pub async fn start_diagnostic(user: Authenticated<User>) -> laravel::Result<Json<Value>> {
    start(
        &user,
        RoundMode::Diagnostic,
        Kind::Normal,
        "There are no approved questions yet.",
    )
    .await
}

#[laravel::input]
#[validate(anyone)]
pub struct AnswerForm {
    round_id: u64,
    question_id: u64,
    chosen_index: i16,
    ms_taken: Option<i32>,
}

/// Records an answer and returns the result: the first time the correct answer is revealed.
pub async fn answer(user: Authenticated<User>, Valid(form): Valid<AnswerForm>) -> laravel::Result<Json<Value>> {
    if !(0..4).contains(&form.chosen_index) {
        invalid!(chosen_index => "Choose one of the four options.");
    }
    if form.ms_taken.is_some_and(|ms| ms < 0) {
        invalid!(ms_taken => "Time cannot be negative.");
    }
    let input = AnswerInput {
        round_id: form.round_id,
        question_id: form.question_id,
        chosen_index: form.chosen_index,
        ms_taken: form.ms_taken,
    };
    match rounds::answer(user.id, input).await? {
        Ok(result) => Ok(json_of(&result)),
        // Someone else's round looks the same as a missing one.
        Err(AnswerError::RoundNotFound) => laravel::abort!(404),
        Err(AnswerError::NotInRound) => laravel::abort!(422, "That question is not in this round."),
    }
}
