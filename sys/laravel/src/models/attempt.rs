use laravel::model::{BelongsTo, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Question, User};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum AttemptMode {
    Diagnostic,
    Round,
    Review,
    Boss,
}

#[model]
pub struct Attempt {
    pub id: u64,
    pub user_id: u64,
    pub question_id: u64,
    pub chosen_index: i16,
    pub is_correct: bool,
    pub mode: AttemptMode,
    pub answered_at: Timestamp,
    pub ms_taken: Option<i32>,
    /// The round this answer belongs to (one answer per question in a round).
    pub round_id: Option<u64>,
    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub question: BelongsTo<Question>,
}
