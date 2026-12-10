//! Reads the question-file JSON (spec §7) and checks every rule, reporting each problem with the
//! question id and the field name.
//!
//! ```json
//! { "batch": "kpop-2026-12-week2", "level": "Eiken Pre-2", "status": "draft-needs-review",
//!   "questions": [ { "id": "q1", "topic": "Passive voice", "theme": "Awards",
//!     "stem": "... ____ ...", "options": ["was","were","is","has"], "answer": 0,
//!     "explanation": "...", "source_url": "https://..." } ] }
//! ```
//!
//! The file's `status` is read but ignored: imported questions are always drafts.

use std::collections::HashSet;

use serde::Serialize;
use serde_json::Value;

use super::Warning;
use super::checks;

pub const MAX_QUESTIONS_PER_FILE: usize = 300;
pub const MAX_FILE_BYTES: usize = 1_000_000;
pub const OPTION_COUNT: usize = 4;
const BLANK: &str = "____";

/// One problem, with its place.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Issue {
    /// `None` for a problem in the file as a whole.
    pub question: Option<String>,
    pub field: String,
    pub message: String,
}

impl Issue {
    fn file(field: &str, message: impl Into<String>) -> Issue {
        Issue {
            question: None,
            field: field.into(),
            message: message.into(),
        }
    }
}

impl std::fmt::Display for Issue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.question {
            Some(q) => write!(f, "{q} · {}: {}", self.field, self.message),
            None => write!(f, "{}: {}", self.field, self.message),
        }
    }
}

/// A question that passed every rule, with the topic resolved to the stored name.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ValidQuestion {
    pub external_id: String,
    pub topic: String,
    pub level: String,
    pub theme: Option<String>,
    pub stem: String,
    pub options: Vec<String>,
    pub answer_index: i16,
    pub explanation: String,
    pub source_url: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ParsedBatch {
    pub batch: Option<String>,
    pub questions: Vec<ValidQuestion>,
    pub issues: Vec<Issue>,
    pub warnings: Vec<Warning>,
}

impl ParsedBatch {
    /// A file with any issue can't be imported.
    pub fn is_importable(&self) -> bool {
        self.issues.is_empty() && !self.questions.is_empty()
    }
}

fn text(value: &Value) -> Option<&str> {
    value.as_str().map(str::trim).filter(|s| !s.is_empty())
}

/// Parses and validates `json`. `topic_names` are the stored topic names (matched ignoring case
/// and surrounding spaces).
pub fn parse_batch(json: &str, topic_names: &[String]) -> ParsedBatch {
    let mut issues = Vec::new();
    let mut questions = Vec::new();

    if json.len() > MAX_FILE_BYTES {
        issues.push(Issue::file("file", format!("larger than {} KB", MAX_FILE_BYTES / 1000)));
        return ParsedBatch {
            batch: None,
            questions,
            issues,
            warnings: vec![],
        };
    }
    let root: Value = match serde_json::from_str(json) {
        Ok(v) => v,
        Err(e) => {
            issues.push(Issue::file("file", format!("not valid JSON ({e})")));
            return ParsedBatch {
                batch: None,
                questions,
                issues,
                warnings: vec![],
            };
        }
    };
    let Some(root) = root.as_object() else {
        issues.push(Issue::file("file", "the top level must be an object"));
        return ParsedBatch {
            batch: None,
            questions,
            issues,
            warnings: vec![],
        };
    };

    let batch = root.get("batch").and_then(text).map(str::to_string);
    match root.get("batch") {
        None => issues.push(Issue::file("batch", "is required")),
        Some(v) if text(v).is_none() => issues.push(Issue::file("batch", "must be a non-empty text")),
        Some(_) => {}
    }
    if batch.as_deref().is_some_and(|b| b.chars().count() > 100) {
        issues.push(Issue::file("batch", "must be at most 100 characters"));
    }
    let file_level = root.get("level").and_then(text).map(str::to_string);
    if file_level.is_none() {
        issues.push(Issue::file("level", "is required"));
    }

    let Some(items) = root.get("questions").and_then(Value::as_array) else {
        issues.push(Issue::file("questions", "must be a list"));
        return ParsedBatch {
            batch,
            questions,
            issues,
            warnings: vec![],
        };
    };
    if items.is_empty() {
        issues.push(Issue::file("questions", "the list is empty"));
    }
    if items.len() > MAX_QUESTIONS_PER_FILE {
        issues.push(Issue::file(
            "questions",
            format!("more than {MAX_QUESTIONS_PER_FILE} questions; split the file"),
        ));
        return ParsedBatch {
            batch,
            questions,
            issues,
            warnings: vec![],
        };
    }

    let mut seen_ids: HashSet<String> = HashSet::new();
    for (index, item) in items.iter().enumerate() {
        let position = format!("#{}", index + 1);
        let Some(obj) = item.as_object() else {
            issues.push(Issue {
                question: Some(position),
                field: "question".into(),
                message: "must be an object".into(),
            });
            continue;
        };

        let id = obj.get("id").and_then(text).map(str::to_string);
        let label = id.clone().unwrap_or(position);
        let mut found: Vec<(&'static str, String)> = Vec::new();
        let mut fail = |field: &'static str, message: String| found.push((field, message));

        match &id {
            None => fail("id", "is required".into()),
            Some(i) if i.chars().count() > 64 => fail("id", "must be at most 64 characters".into()),
            Some(i) if !seen_ids.insert(i.clone()) => fail("id", "is used by more than one question".into()),
            Some(_) => {}
        }

        let topic = match obj.get("topic").and_then(text) {
            None => {
                fail("topic", "is required".into());
                None
            }
            Some(name) => match topic_names.iter().find(|t| t.trim().eq_ignore_ascii_case(name)) {
                Some(found_name) => Some(found_name.clone()),
                None => {
                    fail("topic", format!("unknown topic “{name}”"));
                    None
                }
            },
        };

        let stem = obj.get("stem").and_then(text).map(str::to_string);
        match &stem {
            None => fail("stem", "is required".into()),
            Some(s) => match count_blanks(s) {
                1 => {}
                0 => fail("stem", format!("needs a blank written as {BLANK}")),
                n => fail("stem", format!("has {n} blanks; exactly one {BLANK} is allowed")),
            },
        }

        let options: Option<Vec<String>> = match obj.get("options").and_then(Value::as_array) {
            None => {
                fail("options", "must be a list of 4 choices".into());
                None
            }
            Some(list) if list.len() != OPTION_COUNT => {
                fail(
                    "options",
                    format!("must have exactly {OPTION_COUNT} choices (has {})", list.len()),
                );
                None
            }
            Some(list) => {
                let texts: Vec<Option<&str>> = list.iter().map(text).collect();
                if texts.iter().any(Option::is_none) {
                    fail("options", "every choice must be a non-empty text".into());
                    None
                } else {
                    let texts: Vec<String> = texts.into_iter().flatten().map(str::to_string).collect();
                    let distinct: HashSet<String> = texts.iter().map(|t| t.to_lowercase()).collect();
                    if distinct.len() != OPTION_COUNT {
                        fail("options", "choices must all be different".into());
                        None
                    } else {
                        Some(texts)
                    }
                }
            }
        };

        let answer = match obj.get("answer") {
            None => {
                fail("answer", "is required".into());
                None
            }
            Some(v) => match v.as_i64() {
                Some(n) if (0..OPTION_COUNT as i64).contains(&n) => Some(n as i16),
                Some(n) => {
                    fail("answer", format!("must be 0 to {} (is {n})", OPTION_COUNT - 1));
                    None
                }
                None => {
                    fail("answer", "must be a whole number from 0 to 3".into());
                    None
                }
            },
        };

        let explanation = obj.get("explanation").and_then(text).map(str::to_string);
        if explanation.is_none() {
            fail("explanation", "must not be empty".into());
        }

        let source_url = match obj.get("source_url") {
            None | Some(Value::Null) => None,
            Some(v) => match text(v) {
                Some(u)
                    if (u.starts_with("https://") || u.starts_with("http://")) && !u.contains(char::is_whitespace) =>
                {
                    Some(u.to_string())
                }
                Some(_) => {
                    fail(
                        "source_url",
                        "must be a web address starting with http:// or https://".into(),
                    );
                    None
                }
                None => None, // an empty string means "no source"
            },
        };
        let theme = obj.get("theme").and_then(text).map(str::to_string);
        let level = obj
            .get("level")
            .and_then(text)
            .map(str::to_string)
            .or_else(|| file_level.clone());

        let had_problems = !found.is_empty();
        for (field, message) in found {
            issues.push(Issue {
                question: Some(label.clone()),
                field: field.into(),
                message,
            });
        }
        if had_problems {
            continue;
        }
        if let (Some(id), Some(topic), Some(stem), Some(options), Some(answer_index), Some(explanation), Some(level)) =
            (id, topic, stem, options, answer, explanation, level)
        {
            questions.push(ValidQuestion {
                external_id: id,
                topic,
                level,
                theme,
                stem,
                options,
                answer_index,
                explanation,
                source_url,
            });
        }
    }

    let warnings = checks::warnings(&questions);
    ParsedBatch {
        batch,
        questions,
        issues,
        warnings,
    }
}

/// Counts blanks: runs of 4 or more underscores.
pub fn count_blanks(stem: &str) -> usize {
    let mut count = 0;
    let mut run = 0;
    for c in stem.chars() {
        if c == '_' {
            run += 1;
        } else {
            if run >= BLANK.len() {
                count += 1;
            }
            run = 0;
        }
    }
    if run >= BLANK.len() {
        count += 1;
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn topics() -> Vec<String> {
        ["Tenses", "Passive voice", "Gerunds"].map(String::from).to_vec()
    }

    fn question(id: &str) -> Value {
        json!({
            "id": id, "topic": "Passive voice", "theme": "Awards",
            "stem": "Our favorite group ____ named Artist of the Year last night!",
            "options": ["was", "were", "is", "has"], "answer": 0,
            "explanation": "Passive, past: 'group' is singular and 'last night' is past.",
            "source_url": "https://example.com/news"
        })
    }

    fn file(questions: Vec<Value>) -> String {
        json!({ "batch": "demo-1", "level": "Eiken Pre-2", "status": "draft-needs-review", "questions": questions })
            .to_string()
    }

    fn parse(questions: Vec<Value>) -> ParsedBatch {
        parse_batch(&file(questions), &topics())
    }

    fn with(mut q: Value, field: &str, value: Value) -> Value {
        q[field] = value;
        q
    }

    fn only_issue(p: &ParsedBatch) -> &Issue {
        assert_eq!(p.issues.len(), 1, "{:?}", p.issues);
        &p.issues[0]
    }

    #[test]
    fn a_valid_file_parses_and_resolves_the_topic_name() {
        let p = parse(vec![with(question("q1"), "topic", json!("  passive VOICE "))]);
        assert!(p.is_importable(), "{:?}", p.issues);
        assert_eq!(p.batch.as_deref(), Some("demo-1"));
        let q = &p.questions[0];
        assert_eq!(
            (q.external_id.as_str(), q.topic.as_str(), q.level.as_str()),
            ("q1", "Passive voice", "Eiken Pre-2")
        );
        assert_eq!(q.answer_index, 0);
    }

    #[test]
    fn the_files_status_is_ignored() {
        // "status" may say anything (even "approved"): the importer always saves drafts.
        let json =
            json!({ "batch": "b", "level": "L", "status": "approved", "questions": [question("q1")] }).to_string();
        assert!(parse_batch(&json, &topics()).is_importable());
    }

    #[test]
    fn five_options_are_rejected_with_the_place() {
        let p = parse(vec![with(question("q7"), "options", json!(["a", "b", "c", "d", "e"]))]);
        let i = only_issue(&p);
        assert_eq!((i.question.as_deref(), i.field.as_str()), (Some("q7"), "options"));
        assert!(i.message.contains("exactly 4"), "{}", i.message);
        assert!(!p.is_importable());
    }

    #[test]
    fn three_options_are_rejected() {
        assert_eq!(
            only_issue(&parse(vec![with(question("q1"), "options", json!(["a", "b", "c"]))])).field,
            "options"
        );
    }

    #[test]
    fn an_answer_out_of_range_or_not_a_number_is_rejected() {
        for bad in [json!(4), json!(-1), json!("0"), json!(1.5), Value::Null] {
            let p = parse(vec![with(question("q1"), "answer", bad.clone())]);
            assert_eq!(only_issue(&p).field, "answer", "{bad}");
        }
        assert!(parse(vec![with(question("q1"), "answer", json!(3))]).is_importable());
    }

    #[test]
    fn an_unknown_topic_is_rejected_and_named() {
        let p = parse(vec![with(question("q1"), "topic", json!("Magic"))]);
        assert!(only_issue(&p).message.contains("Magic"));
        assert_eq!(p.issues[0].field, "topic");
    }

    #[test]
    fn the_stem_needs_exactly_one_blank() {
        let none = parse(vec![with(question("q1"), "stem", json!("No blank here."))]);
        let two = parse(vec![with(question("q1"), "stem", json!("A ____ and a ____ here."))]);
        assert!(only_issue(&none).message.contains("needs a blank"));
        assert!(only_issue(&two).message.contains("2 blanks"));
        // a longer run of underscores is still one blank
        assert!(parse(vec![with(question("q1"), "stem", json!("A ________ here."))]).is_importable());
    }

    #[test]
    fn an_empty_explanation_is_rejected() {
        assert_eq!(
            only_issue(&parse(vec![with(question("q1"), "explanation", json!("  "))])).field,
            "explanation"
        );
        let mut q = question("q1");
        q.as_object_mut().unwrap().remove("explanation");
        assert_eq!(only_issue(&parse(vec![q])).field, "explanation");
    }

    #[test]
    fn duplicate_ids_are_rejected_on_the_second() {
        let p = parse(vec![question("q1"), question("q1")]);
        let i = only_issue(&p);
        assert_eq!((i.question.as_deref(), i.field.as_str()), (Some("q1"), "id"));
        assert_eq!(p.questions.len(), 1);
    }

    #[test]
    fn identical_choices_are_rejected() {
        let p = parse(vec![with(
            question("q1"),
            "options",
            json!(["was", "Was", "is", "has"]),
        )]);
        assert!(only_issue(&p).message.contains("different"));
    }

    #[test]
    fn a_source_url_must_be_a_web_address_or_missing() {
        assert_eq!(
            only_issue(&parse(vec![with(
                question("q1"),
                "source_url",
                json!("javascript:alert(1)")
            )]))
            .field,
            "source_url"
        );
        assert!(
            parse(vec![with(question("q1"), "source_url", json!(""))]).questions[0]
                .source_url
                .is_none()
        );
        let mut q = question("q1");
        q.as_object_mut().unwrap().remove("source_url");
        assert!(parse(vec![q]).is_importable());
    }

    #[test]
    fn every_problem_is_reported_not_just_the_first() {
        let bad = json!({ "id": "q1", "topic": "Magic", "stem": "no blank", "options": ["a"], "answer": 9, "explanation": "" });
        let p = parse(vec![bad]);
        let fields: Vec<&str> = p.issues.iter().map(|i| i.field.as_str()).collect();
        assert_eq!(fields, vec!["topic", "stem", "options", "answer", "explanation"]);
    }

    #[test]
    fn problems_in_one_question_do_not_hide_the_others() {
        let p = parse(vec![
            question("q1"),
            with(question("q2"), "answer", json!(9)),
            question("q3"),
        ]);
        assert_eq!(p.questions.len(), 2);
        assert_eq!(only_issue(&p).question.as_deref(), Some("q2"));
        assert!(!p.is_importable(), "any issue blocks the whole file");
    }

    #[test]
    fn a_question_without_an_id_is_named_by_its_position() {
        let mut q = question("x");
        q.as_object_mut().unwrap().remove("id");
        let p = parse(vec![question("q1"), q]);
        assert_eq!(only_issue(&p).question.as_deref(), Some("#2"));
    }

    #[test]
    fn file_level_problems_are_reported() {
        assert!(
            only_issue(&parse_batch("not json", &topics()))
                .message
                .contains("not valid JSON")
        );
        assert!(only_issue(&parse_batch("[1]", &topics())).message.contains("object"));
        let no_batch = json!({ "level": "L", "questions": [question("q1")] }).to_string();
        assert_eq!(only_issue(&parse_batch(&no_batch, &topics())).field, "batch");
        let no_questions = json!({ "batch": "b", "level": "L", "questions": [] }).to_string();
        assert!(!parse_batch(&no_questions, &topics()).is_importable());
    }

    #[test]
    fn a_per_question_level_overrides_the_files() {
        let p = parse(vec![with(question("q1"), "level", json!("Eiken 2"))]);
        assert_eq!(p.questions[0].level, "Eiken 2");
    }

    #[test]
    fn too_many_questions_ask_to_split_the_file() {
        let many: Vec<Value> = (0..=MAX_QUESTIONS_PER_FILE)
            .map(|i| question(&format!("q{i}")))
            .collect();
        assert!(only_issue(&parse(many)).message.contains("split"));
    }

    #[test]
    fn warnings_come_with_a_valid_file_and_do_not_block_it() {
        let q = with(
            with(question("q1"), "stem", json!("Yesterday Minho ____ a song.")),
            "source_url",
            Value::Null,
        );
        let p = parse(vec![q]);
        assert!(p.is_importable());
        assert_eq!(p.warnings.len(), 1);
    }
}
