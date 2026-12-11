//! Importing a question file: preview (nothing saved), then commit (always as drafts).
//!
//! An existing question (same batch + file id) is never overwritten silently: the preview lists
//! what differs, and the admin chooses "skip" or "update". Update applies to drafts only; a
//! question that was already approved or retired is protected, because answers were recorded
//! against its wording (replace it with a new question instead).

use std::collections::HashMap;

use laravel::db::{self, Json};
use laravel::model::{create, update};
use serde::Serialize;

use crate::content::{Issue, ParsedBatch, ValidQuestion, Warning, parse_batch};
use crate::models::{Question, QuestionStatus, Topic};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OnExisting {
    Skip,
    Update,
}

impl OnExisting {
    pub fn parse(value: &str) -> OnExisting {
        if value == "update" {
            OnExisting::Update
        } else {
            OnExisting::Skip
        }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct TopicCount {
    pub topic: String,
    pub count: usize,
}

/// A question already in the database whose content differs from the file.
#[derive(Clone, Debug, Serialize)]
pub struct ExistingChange {
    pub external_id: String,
    pub status: QuestionStatus,
    pub changed_fields: Vec<String>,
    /// Whether "update" can change it (drafts only).
    pub can_update: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct Preview {
    pub batch: Option<String>,
    pub total: usize,
    pub new_count: usize,
    pub unchanged_count: usize,
    pub per_topic: Vec<TopicCount>,
    pub issues: Vec<Issue>,
    pub warnings: Vec<Warning>,
    pub existing_changes: Vec<ExistingChange>,
    /// No issues and at least one question: the file can be committed.
    pub importable: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Report {
    pub created: usize,
    pub updated: usize,
    pub unchanged: usize,
    /// Existing questions left as they are (the admin chose "skip").
    pub skipped: usize,
    /// Existing, already approved or retired questions that differ but may not be overwritten.
    pub protected: usize,
}

async fn topic_ids() -> laravel::Result<HashMap<String, u64>> {
    Ok(Topic::query()
        .get()
        .await?
        .into_iter()
        .map(|t| (t.name, t.id))
        .collect())
}

async fn parse_against_db(json: &str) -> laravel::Result<(ParsedBatch, HashMap<String, u64>)> {
    let topics = topic_ids().await?;
    let names: Vec<String> = topics.keys().cloned().collect();
    Ok((parse_batch(json, &names), topics))
}

/// Which fields of `existing` differ from the file's question.
fn changed_fields(existing: &Question, new: &ValidQuestion, new_topic_id: u64) -> Vec<String> {
    let mut changed = Vec::new();
    let mut check = |name: &str, differs: bool| {
        if differs {
            changed.push(name.to_string());
        }
    };
    check("topic", existing.topic_id != new_topic_id);
    check("level", existing.level != new.level);
    check("theme", existing.theme != new.theme);
    check("stem", existing.stem != new.stem);
    check("options", existing.options.0 != new.options);
    check("answer", existing.answer_index != new.answer_index);
    check("explanation", existing.explanation != new.explanation);
    check("source_url", existing.source_url != new.source_url);
    changed
}

async fn existing_by_id(batch: &str) -> laravel::Result<HashMap<String, Question>> {
    Ok(Question::query()
        .filter(Question::bank())
        .filter(Question::batch.eq(batch))
        .get()
        .await?
        .into_iter()
        .filter_map(|q| q.external_id.clone().map(|id| (id, q)))
        .collect())
}

/// Validates the file and shows what a commit would do. Saves nothing.
pub async fn preview(json: &str) -> laravel::Result<Preview> {
    let (parsed, topics) = parse_against_db(json).await?;
    let existing = match &parsed.batch {
        Some(batch) => existing_by_id(batch).await?,
        None => HashMap::new(),
    };

    let mut per_topic: Vec<TopicCount> = Vec::new();
    for q in &parsed.questions {
        match per_topic.iter_mut().find(|t| t.topic == q.topic) {
            Some(t) => t.count += 1,
            None => per_topic.push(TopicCount {
                topic: q.topic.clone(),
                count: 1,
            }),
        }
    }
    per_topic.sort_by(|a, b| a.topic.cmp(&b.topic));

    let (mut new_count, mut unchanged_count) = (0, 0);
    let mut existing_changes = Vec::new();
    for q in &parsed.questions {
        match existing.get(&q.external_id) {
            None => new_count += 1,
            Some(old) => {
                let fields = changed_fields(old, q, topics[&q.topic]);
                if fields.is_empty() {
                    unchanged_count += 1;
                } else {
                    existing_changes.push(ExistingChange {
                        external_id: q.external_id.clone(),
                        status: old.status,
                        changed_fields: fields,
                        can_update: old.status == QuestionStatus::Draft,
                    });
                }
            }
        }
    }

    Ok(Preview {
        batch: parsed.batch.clone(),
        total: parsed.questions.len(),
        new_count,
        unchanged_count,
        per_topic,
        importable: parsed.is_importable(),
        issues: parsed.issues,
        warnings: parsed.warnings,
        existing_changes,
    })
}

/// Saves every question as a draft (all or nothing). The file is validated again here, so a
/// request that skipped the preview can't save a bad file. `Ok(Err(issues))` means it was refused.
pub async fn commit(json: &str, on_existing: OnExisting) -> laravel::Result<Result<Report, Vec<Issue>>> {
    let (parsed, topics) = parse_against_db(json).await?;
    if !parsed.is_importable() {
        return Ok(Err(parsed.issues));
    }
    let batch = parsed.batch.clone().expect("an importable file has a batch");
    let existing = existing_by_id(&batch).await?;

    let report = db::transaction(async |_tx| {
        let mut report = Report::default();
        for q in &parsed.questions {
            let topic_id = topics[&q.topic];
            match existing.get(&q.external_id) {
                None => {
                    create!(Question {
                        topic_id,
                        level: &q.level,
                        theme: q.theme.clone(),
                        stem: &q.stem,
                        options: Json(q.options.clone()),
                        answer_index: q.answer_index,
                        explanation: &q.explanation,
                        source_url: q.source_url.clone(),
                        status: QuestionStatus::Draft,
                        batch: &batch,
                        external_id: &q.external_id,
                    })
                    .await?;
                    report.created += 1;
                }
                Some(old) => {
                    if changed_fields(old, q, topic_id).is_empty() {
                        report.unchanged += 1;
                    } else if on_existing == OnExisting::Skip {
                        report.skipped += 1;
                    } else if old.status != QuestionStatus::Draft {
                        report.protected += 1;
                    } else {
                        let mut old = old.clone();
                        update!(old {
                            topic_id,
                            level: &q.level,
                            theme: q.theme.clone(),
                            stem: &q.stem,
                            options: Json(q.options.clone()),
                            answer_index: q.answer_index,
                            explanation: &q.explanation,
                            source_url: q.source_url.clone(),
                        })
                        .await?;
                        report.updated += 1;
                    }
                }
            }
        }
        Ok(report)
    })
    .await?;

    Ok(Ok(report))
}
