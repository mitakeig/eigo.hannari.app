//! Reviewing questions: edit, approve, retire, replace. Pure database work; the admin pages call it.

use laravel::db::Json;
use laravel::model::{create, update};
use serde::Deserialize;

use crate::models::{Question, QuestionStatus};

/// What the edit form sends.
#[derive(Clone, Debug, Deserialize)]
pub struct QuestionFields {
    pub topic_id: u64,
    pub level: String,
    pub theme: Option<String>,
    pub stem: String,
    pub options: Vec<String>,
    pub answer_index: i16,
    pub explanation: String,
    pub source_url: Option<String>,
}

/// The fields whose change alters what a recorded answer means.
pub fn changes_meaning(question: &Question, new: &QuestionFields) -> bool {
    question.topic_id != new.topic_id
        || question.stem != new.stem
        || question.options.0 != new.options
        || question.answer_index != new.answer_index
}

/// Saves the edit. The caller has already checked that a non-draft question keeps its meaning.
pub async fn save(question: &mut Question, f: QuestionFields) -> laravel::Result<()> {
    update!(question {
        topic_id: f.topic_id,
        level: f.level,
        theme: f.theme,
        stem: f.stem,
        options: Json(f.options),
        answer_index: f.answer_index,
        explanation: f.explanation,
        source_url: f.source_url,
    })
    .await?;
    Ok(())
}

/// draft → approved (shown to the student). Anything else is left alone. Returns whether it changed.
pub async fn approve(question: &mut Question) -> laravel::Result<bool> {
    if question.status != QuestionStatus::Draft {
        return Ok(false);
    }
    update!(question {
        status: QuestionStatus::Approved
    })
    .await?;
    Ok(true)
}

/// draft or approved → retired (rejected / withdrawn). Past answers stay.
pub async fn retire(question: &mut Question) -> laravel::Result<bool> {
    if question.status == QuestionStatus::Retired {
        return Ok(false);
    }
    update!(question {
        status: QuestionStatus::Retired
    })
    .await?;
    Ok(true)
}

/// Copies the question as a new draft (`<id>-v2`, `-v3`, …) and retires the old one, so the old
/// row (and the answers recorded against it) stay as history. Returns the new draft.
pub async fn replace_with_copy(old: &mut Question) -> laravel::Result<Question> {
    let base = old.external_id.clone().unwrap_or_else(|| format!("q{}", old.id));
    let base = base.split("-v").next().unwrap_or(&base).to_string();
    let mut n = 2;
    let new_id = loop {
        let candidate = format!("{base}-v{n}");
        let taken = Question::query()
            .filter(Question::external_id.eq(candidate.as_str()))
            .filter(Question::batch.eq(old.batch.clone().unwrap_or_default().as_str()))
            .exists()
            .await?;
        if !taken {
            break candidate;
        }
        n += 1;
    };

    let copy = create!(Question {
        topic_id: old.topic_id,
        level: &old.level,
        theme: old.theme.clone(),
        stem: &old.stem,
        options: Json(old.options.0.clone()),
        answer_index: old.answer_index,
        explanation: &old.explanation,
        source_url: old.source_url.clone(),
        status: QuestionStatus::Draft,
        batch: old.batch.clone(),
        external_id: new_id,
    })
    .await?;
    update!(old {
        status: QuestionStatus::Retired
    })
    .await?;
    Ok(copy)
}
