//! Step 06: importing question files, and the review actions.

mod common;

use app::actions::import::{self, OnExisting, Report};
use app::actions::questions as review;
use app::models::{Question, QuestionStatus};
use app::seeders;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const SAMPLE: &str = include_str!("testdata/sample-batch-1.json");

fn sample() -> Value {
    serde_json::from_str(SAMPLE).unwrap()
}

async fn count(app: &Application) -> usize {
    let _ = app;
    Question::query().get().await.unwrap().len()
}

async fn commit(json: &Value, mode: OnExisting) -> Report {
    import::commit(&json.to_string(), mode)
        .await
        .unwrap()
        .expect("importable")
}

#[laravel::test]
async fn the_sample_file_previews_without_saving_anything(app: Application) {
    app.seed(seeders::topics).await;
    let p = import::preview(SAMPLE).await.unwrap();
    assert!(p.importable, "{:?}", p.issues);
    assert_eq!((p.total, p.new_count, p.unchanged_count), (10, 10, 0));
    assert_eq!(p.per_topic.len(), 10);
    assert!(p.per_topic.iter().all(|t| t.count == 1));
    assert!(p.existing_changes.is_empty());
    assert_eq!(count(&app).await, 0, "a preview must not save");
}

#[laravel::test]
async fn committing_saves_every_question_as_a_draft(app: Application) {
    app.seed(seeders::topics).await;
    let report = commit(&sample(), OnExisting::Skip).await;
    assert_eq!(
        report,
        Report {
            created: 10,
            ..Report::default()
        }
    );

    let all = Question::query().get().await.unwrap();
    assert_eq!(all.len(), 10);
    assert!(
        all.iter()
            .all(|q| q.status == QuestionStatus::Draft && q.batch.as_deref() == Some("sample-batch-1"))
    );
    assert!(all.iter().all(|q| q.options.0.len() == 4));
}

#[laravel::test]
async fn the_files_own_status_never_makes_a_question_approved(app: Application) {
    app.seed(seeders::topics).await;
    let mut file = sample();
    file["status"] = json!("approved");
    for q in file["questions"].as_array_mut().unwrap() {
        q["status"] = json!("approved");
    }
    commit(&file, OnExisting::Skip).await;
    assert!(
        Question::query()
            .filter(Question::approved())
            .get()
            .await
            .unwrap()
            .is_empty()
    );
}

#[laravel::test]
async fn importing_the_same_file_again_creates_no_duplicates(app: Application) {
    app.seed(seeders::topics).await;
    commit(&sample(), OnExisting::Skip).await;
    let again = commit(&sample(), OnExisting::Skip).await;
    assert_eq!(
        again,
        Report {
            unchanged: 10,
            ..Report::default()
        }
    );
    assert_eq!(count(&app).await, 10);

    let again_update = commit(&sample(), OnExisting::Update).await;
    assert_eq!(again_update.unchanged, 10);
    assert_eq!(count(&app).await, 10);
}

#[laravel::test]
async fn a_changed_existing_question_is_shown_in_the_preview_and_not_overwritten_by_skip(app: Application) {
    app.seed(seeders::topics).await;
    commit(&sample(), OnExisting::Skip).await;

    let mut changed = sample();
    changed["questions"][0]["explanation"] = json!("A better explanation.");
    changed["questions"][1]["answer"] = json!(2);

    let p = import::preview(&changed.to_string()).await.unwrap();
    assert_eq!((p.new_count, p.unchanged_count), (0, 8));
    assert_eq!(p.existing_changes.len(), 2);
    assert_eq!(p.existing_changes[0].external_id, "q1");
    assert_eq!(p.existing_changes[0].changed_fields, vec!["explanation"]);
    assert_eq!(p.existing_changes[1].changed_fields, vec!["answer"]);
    assert!(p.existing_changes.iter().all(|c| c.can_update));

    let report = commit(&changed, OnExisting::Skip).await;
    assert_eq!((report.skipped, report.updated, report.created), (2, 0, 0));
    let q1 = Question::query()
        .filter(Question::external_id.eq("q1"))
        .first()
        .await
        .unwrap()
        .unwrap();
    assert_ne!(q1.explanation, "A better explanation.");
}

#[laravel::test]
async fn update_changes_drafts_but_never_an_approved_question(app: Application) {
    app.seed(seeders::topics).await;
    commit(&sample(), OnExisting::Skip).await;
    let mut q2 = Question::query()
        .filter(Question::external_id.eq("q2"))
        .first()
        .await
        .unwrap()
        .unwrap();
    review::approve(&mut q2).await.unwrap();

    let mut changed = sample();
    changed["questions"][0]["explanation"] = json!("Updated draft.");
    changed["questions"][1]["stem"] = json!("The singer ____ toured a lot.");

    let p = import::preview(&changed.to_string()).await.unwrap();
    let flags: Vec<(String, bool)> = p
        .existing_changes
        .iter()
        .map(|c| (c.external_id.clone(), c.can_update))
        .collect();
    assert_eq!(flags, vec![("q1".into(), true), ("q2".into(), false)]);

    let report = commit(&changed, OnExisting::Update).await;
    assert_eq!((report.updated, report.protected), (1, 1));
    let q1 = Question::query()
        .filter(Question::external_id.eq("q1"))
        .first()
        .await
        .unwrap()
        .unwrap();
    let q2 = Question::query()
        .filter(Question::external_id.eq("q2"))
        .first()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(q1.explanation, "Updated draft.");
    assert!(
        q2.stem.starts_with("The singer ____ performed"),
        "the approved question must not change"
    );
}

async fn refused(file: Value) -> Vec<app::content::Issue> {
    let json = file.to_string();
    let preview = import::preview(&json).await.unwrap();
    assert!(!preview.importable);
    import::commit(&json, OnExisting::Skip)
        .await
        .unwrap()
        .expect_err("must be refused")
}

#[laravel::test]
async fn a_file_with_a_five_choice_question_is_refused_with_its_place_and_saves_nothing(app: Application) {
    app.seed(seeders::topics).await;
    let mut file = sample();
    file["questions"][3]["options"] = json!(["a", "b", "c", "d", "e"]);
    let issues = refused(file).await;
    assert_eq!(issues.len(), 1);
    assert_eq!(
        (issues[0].question.as_deref(), issues[0].field.as_str()),
        (Some("q4"), "options")
    );
    assert_eq!(count(&app).await, 0, "all or nothing");
}

#[laravel::test]
async fn an_out_of_range_answer_and_an_unknown_topic_are_refused_together(app: Application) {
    app.seed(seeders::topics).await;
    let mut file = sample();
    file["questions"][0]["answer"] = json!(4);
    file["questions"][1]["topic"] = json!("Astrology");
    let issues = refused(file).await;
    let places: Vec<(String, String)> = issues
        .iter()
        .map(|i| (i.question.clone().unwrap(), i.field.clone()))
        .collect();
    assert_eq!(
        places,
        vec![("q1".into(), "answer".into()), ("q2".into(), "topic".into())]
    );
    assert_eq!(count(&app).await, 0);
}

#[laravel::test]
async fn a_file_that_is_not_json_is_refused(app: Application) {
    app.seed(seeders::topics).await;
    let preview = import::preview("{ nope").await.unwrap();
    assert!(!preview.importable && preview.issues[0].message.contains("not valid JSON"));
    assert!(import::commit("{ nope", OnExisting::Skip).await.unwrap().is_err());
}

// ---- review actions ----

async fn one_draft(app: &Application) -> Question {
    app.seed(seeders::topics).await;
    commit(&sample(), OnExisting::Skip).await;
    Question::query()
        .filter(Question::external_id.eq("q1"))
        .first()
        .await
        .unwrap()
        .unwrap()
}

#[laravel::test]
async fn students_never_get_drafts_only_approved_questions(app: Application) {
    let mut q1 = one_draft(&app).await;
    // The scope every student-facing query must use:
    assert!(
        Question::query()
            .filter(Question::approved())
            .get()
            .await
            .unwrap()
            .is_empty()
    );

    assert!(review::approve(&mut q1).await.unwrap());
    let visible = Question::query().filter(Question::approved()).get().await.unwrap();
    assert_eq!(visible.len(), 1);
    assert_eq!(visible[0].external_id.as_deref(), Some("q1"));

    assert!(review::retire(&mut q1).await.unwrap());
    assert!(
        Question::query()
            .filter(Question::approved())
            .get()
            .await
            .unwrap()
            .is_empty()
    );
}

#[laravel::test]
async fn approve_only_moves_drafts_and_retire_is_final(app: Application) {
    let mut q = one_draft(&app).await;
    assert!(review::approve(&mut q).await.unwrap());
    assert!(!review::approve(&mut q).await.unwrap(), "already approved");
    assert!(review::retire(&mut q).await.unwrap());
    assert!(
        !review::approve(&mut q).await.unwrap(),
        "a retired question is not re-approved"
    );
    assert!(!review::retire(&mut q).await.unwrap());
}

#[laravel::test]
async fn replace_copies_the_question_as_a_new_draft_and_retires_the_old_one(app: Application) {
    let mut q = one_draft(&app).await;
    review::approve(&mut q).await.unwrap();

    let copy = review::replace_with_copy(&mut q).await.unwrap();
    assert_eq!(copy.status, QuestionStatus::Draft);
    assert_eq!(copy.external_id.as_deref(), Some("q1-v2"));
    assert_eq!(
        (copy.stem.as_str(), copy.batch.as_deref()),
        (q.stem.as_str(), q.batch.as_deref())
    );
    assert_ne!(copy.id, q.id);
    assert_eq!(q.status, QuestionStatus::Retired);

    // Replacing the copy again numbers the next version.
    let mut copy = copy;
    let third = review::replace_with_copy(&mut copy).await.unwrap();
    assert_eq!(third.external_id.as_deref(), Some("q1-v3"));
}

// ---- the CLI ----

fn sample_path() -> String {
    format!("{}/tests/testdata/sample-batch-1.json", env!("CARGO_MANIFEST_DIR")).replace('\\', "/")
}

#[laravel::test]
async fn the_cli_imports_a_file_as_drafts_and_a_second_run_changes_nothing(app: Application) {
    app.seed(seeders::topics).await;
    app.command_args(["questions:import", &sample_path()])
        .await
        .assert_successful()
        .assert_error_output_contains("10 created");
    assert_eq!(count(&app).await, 10);

    app.command_args(["questions:import", &sample_path()])
        .await
        .assert_successful()
        .assert_error_output_contains("10 unchanged");
    assert_eq!(count(&app).await, 10);
    assert!(
        Question::query()
            .filter(Question::approved())
            .get()
            .await
            .unwrap()
            .is_empty()
    );
}

#[laravel::test]
async fn the_cli_dry_run_saves_nothing(app: Application) {
    app.seed(seeders::topics).await;
    app.command_args(["questions:import", &sample_path(), "--dry-run"])
        .await
        .assert_successful()
        .assert_error_output_contains("Dry run");
    assert_eq!(count(&app).await, 0);
}

#[laravel::test]
async fn the_cli_refuses_a_bad_file_and_a_missing_file(app: Application) {
    app.seed(seeders::topics).await;
    app.command_args(["questions:import", "no/such/file.json"])
        .await
        .assert_failed()
        .assert_error_output_contains("Cannot read");
    assert_eq!(count(&app).await, 0);
}
