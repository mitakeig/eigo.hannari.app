use laravel::model::{BelongsTo, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Question, User};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum RoundMode {
    Round,
    Diagnostic,
    /// The weekend boss round (Step 12): 5–10 questions from the week's mistakes.
    Boss,
}

/// A set of questions given to one student: a round of 5, the 30-question diagnostic, or the boss round.
#[model]
pub struct Round {
    pub id: u64,
    pub user_id: u64,
    pub mode: RoundMode,
    pub started_at: Timestamp,
    pub completed_at: Option<Timestamp>,
    #[belongs_to]
    pub user: BelongsTo<User>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum RoundSlot {
    Weak,
    Review,
    Strong,
    Filler,
    Boss,
}

#[model(table = "round_questions")]
pub struct RoundQuestion {
    pub id: u64,
    pub round_id: u64,
    pub question_id: u64,
    pub position: i16,
    pub slot: RoundSlot,
    #[belongs_to]
    pub round: BelongsTo<Round>,
    #[belongs_to]
    pub question: BelongsTo<Question>,
}
