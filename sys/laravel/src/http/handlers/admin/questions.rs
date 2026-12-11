use std::collections::HashMap;

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde::Serialize;
use serde_json::json;

use crate::actions::questions::{self as review, QuestionFields};
use crate::content::{Issue, parse_batch};
use crate::models::{Question, QuestionSource, QuestionStatus, Topic};

pub const INDEX_PATH: &str = "/admin";
/// The most rows one list page shows (the question bank is small).
const LIST_LIMIT: u64 = 500;

#[laravel::query]
pub struct Filters {
    topic: Option<u64>,
    status: Option<QuestionStatus>,
    batch: Option<String>,
}

#[derive(Serialize)]
struct Row {
    id: u64,
    topic: String,
    status: QuestionStatus,
    stem: String,
    batch: Option<String>,
    external_id: Option<String>,
}

/// A school question belongs to one student and is private to her: the admin screens act as if it
/// did not exist (404), whatever its id.
fn bank_only(question: &Question) -> laravel::Result<()> {
    if question.source != QuestionSource::Bank {
        laravel::abort!(404);
    }
    Ok(())
}

async fn topics() -> laravel::Result<Vec<Topic>> {
    Topic::query().order_by(Topic::sort_order.asc()).get().await
}

pub async fn index(Query(filters): Query<Filters>) -> laravel::Result<Page> {
    let topics = topics().await?;
    let names: HashMap<u64, String> = topics.iter().map(|t| (t.id, t.name.clone())).collect();

    let mut query = Question::query().filter(Question::bank());
    if let Some(topic) = filters.topic {
        query = query.filter(Question::topic_id.eq(topic));
    }
    if let Some(status) = filters.status {
        query = query.filter(Question::status.eq(status));
    }
    if let Some(batch) = filters.batch.as_deref().filter(|b| !b.is_empty()) {
        query = query.filter(Question::batch.eq(batch));
    }
    let rows: Vec<Row> = query
        .order_by(Question::id.asc())
        .limit(LIST_LIMIT)
        .get()
        .await?
        .into_iter()
        .map(|q| Row {
            topic: names.get(&q.topic_id).cloned().unwrap_or_default(),
            id: q.id,
            status: q.status,
            stem: q.stem,
            batch: q.batch,
            external_id: q.external_id,
        })
        .collect();

    // Filter choices and totals come from the whole bank, not the filtered list.
    let all = Question::query().filter(Question::bank()).get().await?;
    let mut batches: Vec<String> = all.iter().filter_map(|q| q.batch.clone()).collect();
    batches.sort();
    batches.dedup();
    let count = |s: QuestionStatus| all.iter().filter(|q| q.status == s).count();

    Ok(inertia::render(
        "admin/Questions",
        props! {
            "questions" => &rows,
            "topics" => &topics.iter().map(|t| json!({ "id": t.id, "name": t.name })).collect::<Vec<_>>(),
            "batches" => &batches,
            "filters" => json!({ "topic": filters.topic, "status": filters.status, "batch": filters.batch }),
            "counts" => json!({
                "draft": count(QuestionStatus::Draft),
                "approved": count(QuestionStatus::Approved),
                "retired": count(QuestionStatus::Retired),
            }),
        },
    ))
}

pub async fn edit(question: Question) -> laravel::Result<Page> {
    bank_only(&question)?;
    let topics = topics().await?;
    Ok(inertia::render(
        "admin/QuestionEdit",
        props! {
            "question" => &question,
            "topics" => &topics.iter().map(|t| json!({ "id": t.id, "name": t.name })).collect::<Vec<_>>(),
            // Once published, what the question means can't change (answers were recorded against it).
            "locked" => question.status != QuestionStatus::Draft,
        },
    ))
}

#[laravel::input]
#[validate(anyone)]
pub struct EditForm {
    topic_id: u64,
    #[validate(required)]
    level: String,
    theme: Option<String>,
    #[validate(required)]
    stem: String,
    options: Vec<String>,
    answer_index: i16,
    #[validate(required)]
    explanation: String,
    source_url: Option<String>,
}

/// Runs the same rules as an import on the edited question and returns the first problem per field.
fn problems(form: &EditForm, topic_name: &str) -> Vec<Issue> {
    let file = json!({
        "batch": "edit", "level": form.level,
        "questions": [{
            "id": "edit", "topic": topic_name, "theme": form.theme, "stem": form.stem,
            "options": form.options, "answer": form.answer_index,
            "explanation": form.explanation, "source_url": form.source_url,
        }],
    });
    parse_batch(&file.to_string(), &[topic_name.to_string()]).issues
}

pub async fn update(mut question: Question, Valid(form): Valid<EditForm>) -> laravel::Result<Redirect> {
    bank_only(&question)?;
    let Some(topic) = Topic::find(form.topic_id).await? else {
        invalid!(topic_id => "Choose one of the topics.");
    };
    if let Some(issue) = problems(&form, &topic.name).into_iter().next() {
        match issue.field.as_str() {
            "options" => invalid!(options => issue.message),
            "answer" => invalid!(answer_index => issue.message),
            "explanation" => invalid!(explanation => issue.message),
            "source_url" => invalid!(source_url => issue.message),
            "level" => invalid!(level => issue.message),
            _ => invalid!(stem => issue.message),
        }
    }

    let fields = QuestionFields {
        topic_id: form.topic_id,
        level: form.level.trim().to_string(),
        theme: form.theme.map(|t| t.trim().to_string()).filter(|t| !t.is_empty()),
        stem: form.stem.trim().to_string(),
        options: form.options.iter().map(|o| o.trim().to_string()).collect(),
        answer_index: form.answer_index,
        explanation: form.explanation.trim().to_string(),
        source_url: form.source_url.map(|u| u.trim().to_string()).filter(|u| !u.is_empty()),
    };
    if question.status != QuestionStatus::Draft && review::changes_meaning(&question, &fields) {
        invalid!(stem => "This question is already published, so its topic, sentence, choices and answer can't change \
            (answers were recorded against it). Use “Replace with a new version” instead.");
    }

    review::save(&mut question, fields).await?;
    Ok(Redirect::to(format!("{INDEX_PATH}/questions/{}", question.id)).with("status", "Saved."))
}

/// The two checks a person must tick before anything becomes visible to the student.
#[laravel::input]
#[validate(anyone)]
pub struct Confirm {
    #[serde(default)]
    confirm_one_answer: bool,
    #[serde(default)]
    confirm_explanation: bool,
}

fn require_confirmed(confirm: &Confirm) -> laravel::Result<()> {
    if !confirm.confirm_one_answer {
        invalid!(confirm_one_answer => "Confirm that exactly one choice is correct.");
    }
    if !confirm.confirm_explanation {
        invalid!(confirm_explanation => "Confirm that the explanation is correct.");
    }
    Ok(())
}

pub async fn approve(mut question: Question, Valid(confirm): Valid<Confirm>) -> laravel::Result<Redirect> {
    bank_only(&question)?;
    require_confirmed(&confirm)?;
    let message = if review::approve(&mut question).await? {
        "Approved. Students can now get this question."
    } else {
        "Only a draft can be approved."
    };
    Ok(Redirect::back().with("status", message))
}

pub async fn retire(mut question: Question) -> laravel::Result<Redirect> {
    bank_only(&question)?;
    review::retire(&mut question).await?;
    Ok(Redirect::back().with("status", "Retired. Students no longer get this question."))
}

/// Copies the question as a new draft and retires the old one.
pub async fn replace(mut question: Question) -> laravel::Result<Redirect> {
    bank_only(&question)?;
    let copy = review::replace_with_copy(&mut question).await?;
    Ok(Redirect::to(format!("{INDEX_PATH}/questions/{}", copy.id)).with(
        "status",
        "Made a new draft copy and retired the old question. Edit the copy, then approve it.",
    ))
}

#[laravel::input]
#[validate(anyone)]
pub struct BulkApprove {
    ids: Vec<u64>,
    #[serde(default)]
    confirm_one_answer: bool,
    #[serde(default)]
    confirm_explanation: bool,
}

async fn approve_all(questions: Vec<Question>) -> laravel::Result<usize> {
    let mut approved = 0;
    for mut q in questions {
        if review::approve(&mut q).await? {
            approved += 1;
        }
    }
    Ok(approved)
}

/// Approves the selected drafts (anything not a draft is ignored).
pub async fn bulk_approve(Valid(form): Valid<BulkApprove>) -> laravel::Result<Redirect> {
    require_confirmed(&Confirm {
        confirm_one_answer: form.confirm_one_answer,
        confirm_explanation: form.confirm_explanation,
    })?;
    if form.ids.is_empty() {
        invalid!(ids => "Select at least one question.");
    }
    let drafts = Question::query()
        .filter(Question::id.is_in(form.ids))
        .filter(Question::bank())
        .filter(Question::status.eq(QuestionStatus::Draft))
        .get()
        .await?;
    let approved = approve_all(drafts).await?;
    Ok(Redirect::back().with("status", format!("Approved {approved} question(s).")))
}

#[laravel::input]
#[validate(anyone)]
pub struct BatchApprove {
    #[validate(required)]
    batch: String,
    #[serde(default)]
    confirm_one_answer: bool,
    #[serde(default)]
    confirm_explanation: bool,
}

/// Publishes a whole batch: every draft in it becomes approved.
pub async fn batch_approve(Valid(form): Valid<BatchApprove>) -> laravel::Result<Redirect> {
    require_confirmed(&Confirm {
        confirm_one_answer: form.confirm_one_answer,
        confirm_explanation: form.confirm_explanation,
    })?;
    let drafts = Question::query()
        .filter(Question::batch.eq(form.batch.as_str()))
        .filter(Question::bank())
        .filter(Question::status.eq(QuestionStatus::Draft))
        .get()
        .await?;
    let approved = approve_all(drafts).await?;
    Ok(Redirect::back().with(
        "status",
        format!("Published batch “{}”: approved {approved} question(s).", form.batch),
    ))
}
