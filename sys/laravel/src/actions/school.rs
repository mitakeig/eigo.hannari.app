//! The student's own questions from school tests (Step 12).
//!
//! A school question is an approved question owned by one student: only she gets it (see
//! `Question::visible_to`), the admin screens never list it, and it never joins the shared bank.
//! Entering one creates a review item at step 1 (due tomorrow), like a mistake in a round.

use laravel::db::Json;
use laravel::model::{create, update};
use serde::Serialize;
use serde_json::json;

use super::rounds::{now, timestamp_of};
use crate::content::parse_batch;
use crate::learning::day::Day;
use crate::learning::review::{self, ReviewOutcome};
use crate::models::{Question, QuestionSource, QuestionStatus, ReviewItem, Topic};

pub const MAX_ITEMS: usize = 200;
pub const MAX_STEM: usize = 300;
pub const MAX_OPTION: usize = 80;
pub const MAX_NOTE: usize = 200;
const LEVEL: &str = "School test";
const DEFAULT_NOTE: &str = "From a school test.";

pub struct Entry {
    pub topic_id: u64,
    pub stem: String,
    pub options: Vec<String>,
    pub answer_index: i16,
    pub note: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Item {
    pub id: u64,
    pub topic_id: u64,
    pub topic: String,
    pub stem: String,
    pub options: Vec<String>,
    pub answer_index: i16,
    pub note: Option<String>,
}

/// A rejected form: the field and what is wrong.
pub type Problem = (&'static str, String);

fn mine(user_id: u64) -> laravel::db::Condition {
    Question::source.eq(QuestionSource::School)
        & Question::owner_user_id.eq(user_id)
        & Question::status.eq(QuestionStatus::Approved)
}

/// Checks the form with the same rules as an imported question, plus the length limits.
async fn check(entry: &Entry) -> laravel::Result<Result<(Topic, String), Problem>> {
    let Some(topic) = Topic::find(entry.topic_id).await? else {
        return Ok(Err(("topic_id", "Choose one of the topics.".into())));
    };
    if entry.stem.chars().count() > MAX_STEM {
        return Ok(Err(("stem", format!("Keep the sentence under {MAX_STEM} characters."))));
    }
    if entry.options.iter().any(|o| o.chars().count() > MAX_OPTION) {
        return Ok(Err((
            "options",
            format!("Keep each choice under {MAX_OPTION} characters."),
        )));
    }
    let note = entry.note.as_deref().map(str::trim).filter(|n| !n.is_empty());
    if note.is_some_and(|n| n.chars().count() > MAX_NOTE) {
        return Ok(Err(("note", format!("Keep the note under {MAX_NOTE} characters."))));
    }
    let explanation = note.unwrap_or(DEFAULT_NOTE).to_string();
    let file = json!({
        "batch": "school", "level": LEVEL,
        "questions": [{
            "id": "school", "topic": topic.name, "stem": entry.stem,
            "options": entry.options, "answer": entry.answer_index, "explanation": explanation,
        }],
    });
    if let Some(issue) = parse_batch(&file.to_string(), std::slice::from_ref(&topic.name))
        .issues
        .into_iter()
        .next()
    {
        let field = match issue.field.as_str() {
            "options" => "options",
            "answer" => "answer_index",
            "explanation" => "note",
            _ => "stem",
        };
        return Ok(Err((field, issue.message)));
    }
    Ok(Ok((topic, explanation)))
}

async fn item(question: Question) -> laravel::Result<Item> {
    let topic = Topic::find(question.topic_id)
        .await?
        .map(|t| t.name)
        .unwrap_or_default();
    let note = (question.explanation != DEFAULT_NOTE).then(|| question.explanation.clone());
    Ok(Item {
        id: question.id,
        topic_id: question.topic_id,
        topic,
        stem: question.stem,
        options: question.options.0,
        answer_index: question.answer_index,
        note,
    })
}

pub async fn list(user_id: u64) -> laravel::Result<Vec<Item>> {
    let questions = Question::query()
        .filter(mine(user_id))
        .order_by(Question::id.desc())
        .get()
        .await?;
    let mut items = Vec::new();
    for q in questions {
        items.push(item(q).await?);
    }
    Ok(items)
}

/// Her own school question, or `None` (also when the id belongs to someone else or to the bank).
async fn find(user_id: u64, id: u64) -> laravel::Result<Option<Question>> {
    Question::query()
        .filter(Question::id.eq(id))
        .filter(mine(user_id))
        .first()
        .await
}

pub enum Saved {
    Ok(Item),
    Invalid(Problem),
    TooMany,
}

/// Adds a question and puts it in her review queue (step 1, due tomorrow).
pub async fn create(user_id: u64, entry: Entry, today: Day) -> laravel::Result<Saved> {
    let (topic, explanation) = match check(&entry).await? {
        Ok(ok) => ok,
        Err(problem) => return Ok(Saved::Invalid(problem)),
    };
    if Question::query().filter(mine(user_id)).count().await? as usize >= MAX_ITEMS {
        return Ok(Saved::TooMany);
    }
    let question = create!(Question {
        topic_id: topic.id,
        level: LEVEL,
        stem: entry.stem.trim().to_string(),
        options: Json(entry.options.iter().map(|o| o.trim().to_string()).collect::<Vec<_>>()),
        answer_index: entry.answer_index,
        explanation,
        status: QuestionStatus::Approved,
        source: QuestionSource::School,
        owner_user_id: Some(user_id),
    })
    .await?;
    if let ReviewOutcome::Active { step, due_day } =
        review::on_round_answer(None, false, today).expect("a first mistake always creates a review item")
    {
        create!(ReviewItem {
            user_id,
            question_id: question.id,
            step: step as i16,
            due_at: timestamp_of(due_day),
        })
        .await?;
    }
    Ok(Saved::Ok(item(question).await?))
}

/// Edits her question. `None` when it is not hers.
pub async fn edit(user_id: u64, id: u64, entry: Entry) -> laravel::Result<Option<Result<Item, Problem>>> {
    let Some(mut question) = find(user_id, id).await? else {
        return Ok(None);
    };
    let (topic, explanation) = match check(&entry).await? {
        Ok(ok) => ok,
        Err(problem) => return Ok(Some(Err(problem))),
    };
    update!(question {
        topic_id: topic.id,
        stem: entry.stem.trim().to_string(),
        options: Json(entry.options.iter().map(|o| o.trim().to_string()).collect::<Vec<_>>()),
        answer_index: entry.answer_index,
        explanation: explanation,
    })
    .await?;
    Ok(Some(Ok(item(question).await?)))
}

/// Removes her question: it is retired (her answers stay in her history) and its review ends.
/// `false` when it is not hers.
pub async fn remove(user_id: u64, id: u64) -> laravel::Result<bool> {
    let Some(mut question) = find(user_id, id).await? else {
        return Ok(false);
    };
    update!(question {
        status: QuestionStatus::Retired
    })
    .await?;
    for mut review_item in ReviewItem::query()
        .filter(ReviewItem::question_id.eq(id))
        .filter(ReviewItem::open())
        .get()
        .await?
    {
        update!(review_item {
            graduated_at: Some(now())
        })
        .await?;
    }
    Ok(true)
}
