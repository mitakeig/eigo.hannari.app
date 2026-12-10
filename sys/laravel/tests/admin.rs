//! Step 06 end to end over HTTP: import → review → edit → approve, as the admin.

mod common;

use app::models::{Question, QuestionStatus};
use app::seeders;
use common::admin;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const SAMPLE: &str = include_str!("testdata/sample-batch-1.json");

async fn question(external_id: &str) -> Question {
    Question::query()
        .filter(Question::external_id.eq(external_id))
        .first()
        .await
        .unwrap()
        .unwrap()
}

async fn count_all() -> usize {
    Question::query().get().await.unwrap().len()
}

async fn imported(app: &Application) -> app::models::User {
    app.seed(seeders::topics).await;
    let admin = admin().await;
    app.post("/admin/import/commit")
        .acting_as(&admin)
        .json(json!({ "json": SAMPLE }))
        .await
        .assert_redirect();
    admin
}

fn confirm() -> Value {
    json!({ "confirm_one_answer": true, "confirm_explanation": true })
}

#[laravel::test]
async fn the_preview_page_shows_the_result_and_saves_nothing(app: Application) {
    app.seed(seeders::topics).await;
    let admin = admin().await;
    app.post("/admin/import/preview")
        .acting_as(&admin)
        .json(json!({ "json": SAMPLE }))
        .await
        .assert_inertia()
        .component("admin/ImportPreview")
        .equals("preview.importable", true)
        .equals("preview.total", 10)
        .has_count("preview.per_topic", 10)
        .has_count("preview.issues", 0)
        .has("json");
    assert_eq!(count_all().await, 0);
}

#[laravel::test]
async fn a_bad_file_shows_every_problem_in_the_preview_and_cannot_be_committed(app: Application) {
    app.seed(seeders::topics).await;
    let admin = admin().await;
    let mut file: Value = serde_json::from_str(SAMPLE).unwrap();
    file["questions"][0]["options"] = json!(["a", "b", "c", "d", "e"]);
    file["questions"][1]["answer"] = json!(7);
    file["questions"][2]["topic"] = json!("Astrology");
    let text = file.to_string();

    app.post("/admin/import/preview")
        .acting_as(&admin)
        .json(json!({ "json": text }))
        .await
        .assert_inertia()
        .equals("preview.importable", false)
        .has_count("preview.issues", 3)
        .equals("preview.issues.0.question", "q1")
        .equals("preview.issues.0.field", "options")
        .equals("preview.issues.1.field", "answer")
        .equals("preview.issues.2.field", "topic");

    // A request that skips the preview is refused too.
    app.post("/admin/import/commit")
        .acting_as(&admin)
        .json(json!({ "json": text }))
        .await
        .assert_unprocessable();
    assert_eq!(count_all().await, 0);
}

#[laravel::test]
async fn committing_saves_drafts_and_the_list_shows_them_with_filters(app: Application) {
    let admin = imported(&app).await;
    assert_eq!(count_all().await, 10);

    app.get("/admin")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("admin/Questions")
        .has_count("questions", 10)
        .equals("counts.draft", 10)
        .equals("counts.approved", 0)
        .equals("batches.0", "sample-batch-1");

    app.get("/admin?status=approved")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("questions", 0);
    let topic_id = question("q3").await.topic_id;
    app.get(format!("/admin?topic={topic_id}&status=draft&batch=sample-batch-1"))
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("questions", 1)
        .equals("questions.0.external_id", "q3");
}

#[laravel::test]
async fn importing_the_same_file_twice_does_not_duplicate(app: Application) {
    let admin = imported(&app).await;
    app.post("/admin/import/commit")
        .acting_as(&admin)
        .json(json!({ "json": SAMPLE }))
        .await
        .assert_redirect();
    assert_eq!(count_all().await, 10);
}

fn edit_body(q: &Question) -> Value {
    json!({
        "topic_id": q.topic_id, "level": q.level, "theme": q.theme, "stem": q.stem,
        "options": q.options.0, "answer_index": q.answer_index,
        "explanation": q.explanation, "source_url": q.source_url,
    })
}

#[laravel::test]
async fn a_draft_can_be_edited(app: Application) {
    let admin = imported(&app).await;
    let q = question("q2").await;
    let mut body = edit_body(&q);
    body["stem"] = json!("The singer ____ toured abroad many times.");
    body["options"] = json!(["is", "has", "have", "was"]);
    body["answer_index"] = json!(1);
    body["explanation"] = json!("Present perfect with 'has'.");

    app.put(format!("/admin/questions/{}", q.id))
        .acting_as(&admin)
        .json(&body)
        .await
        .assert_redirect();
    let q = question("q2").await;
    assert_eq!(q.stem, "The singer ____ toured abroad many times.");
    assert_eq!(q.explanation, "Present perfect with 'has'.");
    assert_eq!(q.status, QuestionStatus::Draft);
}

#[laravel::test]
async fn an_edit_with_a_bad_value_is_refused_with_the_field(app: Application) {
    let admin = imported(&app).await;
    let q = question("q2").await;
    let url = format!("/admin/questions/{}", q.id);

    let mut five = edit_body(&q);
    five["options"] = json!(["a", "b", "c", "d", "e"]);
    app.put(&url)
        .acting_as(&admin)
        .json(&five)
        .await
        .assert_unprocessable()
        .assert_invalid(&["options"]);

    let mut no_blank = edit_body(&q);
    no_blank["stem"] = json!("No blank at all.");
    app.put(&url)
        .acting_as(&admin)
        .json(&no_blank)
        .await
        .assert_invalid(&["stem"]);

    let mut range = edit_body(&q);
    range["answer_index"] = json!(4);
    app.put(&url)
        .acting_as(&admin)
        .json(&range)
        .await
        .assert_invalid(&["answer_index"]);

    assert_eq!(question("q2").await.stem, q.stem, "nothing was saved");
}

#[laravel::test]
async fn approving_needs_both_confirmations(app: Application) {
    let admin = imported(&app).await;
    let q = question("q1").await;
    let url = format!("/admin/questions/{}/approve", q.id);

    app.post(&url)
        .acting_as(&admin)
        .json(json!({}))
        .await
        .assert_unprocessable()
        .assert_invalid(&["confirm_one_answer"]);
    app.post(&url)
        .acting_as(&admin)
        .json(json!({ "confirm_one_answer": true, "confirm_explanation": false }))
        .await
        .assert_invalid(&["confirm_explanation"]);
    assert_eq!(question("q1").await.status, QuestionStatus::Draft);

    app.post(&url).acting_as(&admin).json(confirm()).await.assert_redirect();
    assert_eq!(question("q1").await.status, QuestionStatus::Approved);
    assert_eq!(
        Question::query()
            .filter(Question::approved())
            .get()
            .await
            .unwrap()
            .len(),
        1
    );
}

#[laravel::test]
async fn a_published_question_keeps_its_meaning_but_its_explanation_can_be_fixed(app: Application) {
    let admin = imported(&app).await;
    let q = question("q1").await;
    app.post(format!("/admin/questions/{}/approve", q.id))
        .acting_as(&admin)
        .json(confirm())
        .await;
    let q = question("q1").await;
    let url = format!("/admin/questions/{}", q.id);

    app.get(&url)
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("admin/QuestionEdit")
        .equals("locked", true);

    let mut other_answer = edit_body(&q);
    other_answer["answer_index"] = json!(1);
    app.put(&url)
        .acting_as(&admin)
        .json(&other_answer)
        .await
        .assert_unprocessable()
        .assert_invalid(&["stem"]);
    let mut other_stem = edit_body(&q);
    other_stem["stem"] = json!("Our favorite group ____ chosen as the best group.");
    app.put(&url)
        .acting_as(&admin)
        .json(&other_stem)
        .await
        .assert_invalid(&["stem"]);
    assert_eq!(question("q1").await.answer_index, q.answer_index);

    let mut fix = edit_body(&q);
    fix["explanation"] = json!("Passive voice (was + past participle).");
    app.put(&url).acting_as(&admin).json(&fix).await.assert_redirect();
    assert_eq!(
        question("q1").await.explanation,
        "Passive voice (was + past participle)."
    );
}

#[laravel::test]
async fn replace_makes_a_draft_copy_and_retires_the_published_original(app: Application) {
    let admin = imported(&app).await;
    let q = question("q1").await;
    app.post(format!("/admin/questions/{}/approve", q.id))
        .acting_as(&admin)
        .json(confirm())
        .await;

    app.post(format!("/admin/questions/{}/replace", q.id))
        .acting_as(&admin)
        .await
        .assert_redirect();
    assert_eq!(question("q1").await.status, QuestionStatus::Retired);
    assert_eq!(question("q1-v2").await.status, QuestionStatus::Draft);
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
async fn bulk_and_batch_approval_publish_only_drafts_after_confirmation(app: Application) {
    let admin = imported(&app).await;
    let (a, b) = (question("q1").await, question("q2").await);

    app.post("/admin/questions/approve")
        .acting_as(&admin)
        .json(json!({ "ids": [a.id, b.id] }))
        .await
        .assert_invalid(&["confirm_one_answer"]);
    app.post("/admin/questions/approve")
        .acting_as(&admin)
        .json(json!({ "ids": [a.id, b.id], "confirm_one_answer": true, "confirm_explanation": true }))
        .await
        .assert_redirect();
    assert_eq!(
        Question::query()
            .filter(Question::approved())
            .get()
            .await
            .unwrap()
            .len(),
        2
    );

    app.post("/admin/batches/approve")
        .acting_as(&admin)
        .json(json!({ "batch": "sample-batch-1", "confirm_one_answer": true, "confirm_explanation": true }))
        .await
        .assert_redirect();
    assert_eq!(
        Question::query()
            .filter(Question::approved())
            .get()
            .await
            .unwrap()
            .len(),
        10
    );
}

#[laravel::test]
async fn retire_withdraws_a_question_from_students(app: Application) {
    let admin = imported(&app).await;
    let q = question("q1").await;
    app.post(format!("/admin/questions/{}/approve", q.id))
        .acting_as(&admin)
        .json(confirm())
        .await;
    app.post(format!("/admin/questions/{}/retire", q.id))
        .acting_as(&admin)
        .await
        .assert_redirect();
    assert_eq!(question("q1").await.status, QuestionStatus::Retired);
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
async fn the_student_cannot_see_or_use_any_admin_page(app: Application) {
    let _admin = imported(&app).await;
    let student = common::student().await;
    let q = question("q1").await;
    for uri in ["/admin", "/admin/import", &format!("/admin/questions/{}", q.id)] {
        app.get(uri).acting_as(&student).await.assert_not_found();
    }
    app.post(format!("/admin/questions/{}/approve", q.id))
        .acting_as(&student)
        .json(confirm())
        .await
        .assert_not_found();
    assert_eq!(question("q1").await.status, QuestionStatus::Draft);
}
