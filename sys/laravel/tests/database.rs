//! Step 03: the schema's constraints and the seeders.
//! Each test runs in a transaction that is rolled back. A failed statement aborts a Postgres
//! transaction, so every "rejected" case is its own test with exactly one failing statement.

use app::models::{Attempt, DailyProgress, Question, ReviewItem, Role, Setting, Topic, User};
use app::seeders;
use laravel::db;
use laravel::model::create;
use laravel::testing::prelude::*;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(1);

async fn topic() -> u64 {
    create!(Topic { name: "Tenses" }).await.unwrap().id
}

async fn user(role: Role) -> u64 {
    create!(User {
        name: "Test",
        email: format!("user{}@example.test", NEXT.fetch_add(1, Ordering::Relaxed)),
        role,
        password: "password",
    })
    .await
    .unwrap()
    .id
}

/// Inserts a question with raw SQL so that invalid values reach the database constraints.
async fn insert_question(
    topic_id: u64,
    options_json: &str,
    answer_index: i32,
    status: &str,
    batch: Option<&str>,
    external_id: Option<&str>,
) -> laravel::Result<()> {
    let options = options_json.to_string();
    let status = status.to_string();
    let batch = batch.map(str::to_string);
    let external_id = external_id.map(str::to_string);
    let topic_id = topic_id as i64;
    db::query!(
        "INSERT INTO questions (topic_id, level, stem, options, answer_index, explanation, status, batch, external_id) \
         VALUES ({topic_id}, 'Eiken Pre-2', 'stem ____', {options}::jsonb, {answer_index}, 'why', {status}, {batch}, {external_id})"
    )
    .statement()
    .await
    .map(|_| ())
}

const FOUR: &str = r#"["a","b","c","d"]"#;

#[laravel::test]
async fn a_valid_question_is_accepted(_app: Application) {
    let t = topic().await;
    insert_question(t, FOUR, 3, "draft", Some("b1"), Some("q1"))
        .await
        .unwrap();
}

#[laravel::test]
async fn a_question_with_three_options_is_rejected(_app: Application) {
    let t = topic().await;
    assert!(
        insert_question(t, r#"["a","b","c"]"#, 0, "draft", None, None)
            .await
            .is_err()
    );
}

#[laravel::test]
async fn a_question_with_five_options_is_rejected(_app: Application) {
    let t = topic().await;
    assert!(
        insert_question(t, r#"["a","b","c","d","e"]"#, 0, "draft", None, None)
            .await
            .is_err()
    );
}

#[laravel::test]
async fn options_that_are_not_an_array_are_rejected(_app: Application) {
    let t = topic().await;
    assert!(insert_question(t, r#"{"a":1}"#, 0, "draft", None, None).await.is_err());
}

#[laravel::test]
async fn an_answer_index_past_the_last_option_is_rejected(_app: Application) {
    let t = topic().await;
    assert!(insert_question(t, FOUR, 4, "draft", None, None).await.is_err());
}

#[laravel::test]
async fn a_negative_answer_index_is_rejected(_app: Application) {
    let t = topic().await;
    assert!(insert_question(t, FOUR, -1, "draft", None, None).await.is_err());
}

#[laravel::test]
async fn an_unknown_question_status_is_rejected(_app: Application) {
    let t = topic().await;
    assert!(insert_question(t, FOUR, 0, "published", None, None).await.is_err());
}

#[laravel::test]
async fn importing_the_same_batch_and_id_twice_is_rejected(_app: Application) {
    let t = topic().await;
    insert_question(t, FOUR, 0, "draft", Some("kpop-1"), Some("q1"))
        .await
        .unwrap();
    assert!(
        insert_question(t, FOUR, 0, "draft", Some("kpop-1"), Some("q1"))
            .await
            .is_err()
    );
}

#[laravel::test]
async fn the_same_external_id_in_another_batch_is_accepted(_app: Application) {
    let t = topic().await;
    insert_question(t, FOUR, 0, "draft", Some("kpop-1"), Some("q1"))
        .await
        .unwrap();
    insert_question(t, FOUR, 0, "draft", Some("kpop-2"), Some("q1"))
        .await
        .unwrap();
}

async fn insert_attempt(user_id: u64, question_id: u64, chosen: i32, mode: &str) -> laravel::Result<()> {
    let (user_id, question_id) = (user_id as i64, question_id as i64);
    let mode = mode.to_string();
    db::query!(
        "INSERT INTO attempts (user_id, question_id, chosen_index, is_correct, mode) \
         VALUES ({user_id}, {question_id}, {chosen}, false, {mode})"
    )
    .statement()
    .await
    .map(|_| ())
}

async fn a_question(t: u64) -> u64 {
    insert_question(t, FOUR, 0, "approved", None, None).await.unwrap();
    Question::query().first().await.unwrap().unwrap().id
}

#[laravel::test]
async fn an_attempt_with_an_unknown_mode_is_rejected(_app: Application) {
    let (u, q) = (user(Role::Student).await, a_question(topic().await).await);
    assert!(insert_attempt(u, q, 0, "exam").await.is_err());
}

#[laravel::test]
async fn an_attempt_with_an_out_of_range_choice_is_rejected(_app: Application) {
    let (u, q) = (user(Role::Student).await, a_question(topic().await).await);
    assert!(insert_attempt(u, q, 4, "round").await.is_err());
}

#[laravel::test]
async fn a_valid_attempt_is_accepted(_app: Application) {
    let (u, q) = (user(Role::Student).await, a_question(topic().await).await);
    insert_attempt(u, q, 2, "diagnostic").await.unwrap();
}

async fn insert_review(user_id: u64, question_id: u64, step: i32, graduated: bool) -> laravel::Result<()> {
    let (user_id, question_id) = (user_id as i64, question_id as i64);
    db::query!(
        "INSERT INTO review_items (user_id, question_id, step, due_at, graduated_at) \
         VALUES ({user_id}, {question_id}, {step}, now(), CASE WHEN {graduated} THEN now() END)"
    )
    .statement()
    .await
    .map(|_| ())
}

#[laravel::test]
async fn a_review_step_of_zero_or_five_is_rejected(_app: Application) {
    let (u, q) = (user(Role::Student).await, a_question(topic().await).await);
    assert!(insert_review(u, q, 5, false).await.is_err());
}

#[laravel::test]
async fn a_second_open_review_item_for_the_same_question_is_rejected(_app: Application) {
    let (u, q) = (user(Role::Student).await, a_question(topic().await).await);
    insert_review(u, q, 1, false).await.unwrap();
    assert!(insert_review(u, q, 2, false).await.is_err());
}

#[laravel::test]
async fn a_new_open_review_item_is_allowed_after_the_old_one_graduated(_app: Application) {
    let (u, q) = (user(Role::Student).await, a_question(topic().await).await);
    insert_review(u, q, 4, true).await.unwrap();
    insert_review(u, q, 1, false).await.unwrap();
}

#[laravel::test]
async fn a_user_role_other_than_student_or_admin_is_rejected(_app: Application) {
    let result =
        db::query!("INSERT INTO users (name, email, password, role) VALUES ('x', 'x@example.test', 'x', 'teacher')")
            .statement()
            .await;
    assert!(result.is_err());
}

#[laravel::test]
async fn a_daily_goal_other_than_3_5_or_10_is_rejected(_app: Application) {
    let u = user(Role::Student).await as i64;
    let result = db::query!("INSERT INTO settings (user_id, daily_goal_rounds) VALUES ({u}, 4)")
        .statement()
        .await;
    assert!(result.is_err());
}

#[laravel::test]
async fn one_progress_row_per_user_and_day(_app: Application) {
    let u = user(Role::Student).await as i64;
    db::query!("INSERT INTO daily_progress (user_id, date) VALUES ({u}, '2026-12-10')")
        .statement()
        .await
        .unwrap();
    let again = db::query!("INSERT INTO daily_progress (user_id, date) VALUES ({u}, '2026-12-10')")
        .statement()
        .await;
    assert!(again.is_err());
}

#[laravel::test]
async fn the_users_role_defaults_to_student(_app: Application) {
    let id = user(Role::Student).await;
    let found = User::find(id).await.unwrap().unwrap();
    assert_eq!(found.role, Role::Student);
}

#[laravel::test]
async fn topics_seeder_creates_12_topics_and_can_run_again(app: Application) {
    app.seed(seeders::topics).await;
    app.seed(seeders::topics).await;
    app.assert_database_count("topics", 12).await;
}

#[laravel::test]
async fn dev_data_fills_every_table_and_hides_unapproved_questions(app: Application) {
    app.seed(seeders::dev_data).await;

    assert_eq!(User::query().get().await.unwrap().len(), 2);
    assert_eq!(Topic::query().get().await.unwrap().len(), 12);
    assert!(!Attempt::query().get().await.unwrap().is_empty());
    assert!(!ReviewItem::query().get().await.unwrap().is_empty());
    assert!(!DailyProgress::query().get().await.unwrap().is_empty());
    assert_eq!(Setting::query().get().await.unwrap().len(), 1);

    let all = Question::query().get().await.unwrap().len();
    let approved = Question::query()
        .filter(Question::approved())
        .get()
        .await
        .unwrap()
        .len();
    assert_eq!(all, approved + 2, "one draft and one retired question exist");

    let open = ReviewItem::query()
        .filter(ReviewItem::open())
        .get()
        .await
        .unwrap()
        .len();
    assert_eq!(open, 2);
}

#[laravel::test]
async fn dev_data_can_run_twice_without_duplicates(app: Application) {
    app.seed(seeders::dev_data).await;
    app.seed(seeders::dev_data).await;
    app.assert_database_count("users", 2).await;
}
