use laravel::db::{Condition, Json};
use laravel::model::{BelongsTo, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::Topic;

/// `draft` (imported, not yet approved) → `approved` (shown to the student) → `retired`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum QuestionStatus {
    Draft,
    Approved,
    Retired,
}

#[model]
pub struct Question {
    pub id: u64,
    pub topic_id: u64,
    pub level: String,
    pub theme: Option<String>,
    pub stem: String,
    /// Exactly four choices (enforced by a CHECK constraint).
    pub options: Json<Vec<String>>,
    pub answer_index: i16,
    pub explanation: String,
    pub source_url: Option<String>,
    #[default]
    pub status: QuestionStatus,
    pub batch: Option<String>,
    pub external_id: Option<String>,
    pub created_at: Timestamp,
    #[belongs_to]
    pub topic: BelongsTo<Topic>,
}

impl Question {
    /// The only questions a student may ever receive.
    pub fn approved() -> Condition {
        Question::status.eq(QuestionStatus::Approved)
    }
}
