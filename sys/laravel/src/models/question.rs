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

/// Where a question comes from: the shared bank (imported, admin-approved) or one a student typed
/// in from a school test (private to that student, Step 12).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum QuestionSource {
    Bank,
    School,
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
    #[default]
    pub source: QuestionSource,
    /// Set exactly when `source` is `school`: the only student who may see the question.
    pub owner_user_id: Option<u64>,
    #[belongs_to]
    pub topic: BelongsTo<Topic>,
}

impl Question {
    /// Approved questions (a student still only gets those from [`Question::visible_to`]).
    pub fn approved() -> Condition {
        Question::status.eq(QuestionStatus::Approved)
    }

    /// The shared bank: everything the admin imports, reviews and approves. School questions are
    /// never part of it (admin screens, imports and the diagnostic use this).
    pub fn bank() -> Condition {
        Question::source.eq(QuestionSource::Bank)
    }

    /// The only questions one student may ever receive: approved bank questions and her own
    /// approved school questions. Never a draft, a retired question or someone else's.
    pub fn visible_to(user_id: u64) -> Condition {
        Question::approved()
            & (Question::bank() | (Question::source.eq(QuestionSource::School) & Question::owner_user_id.eq(user_id)))
    }
}
