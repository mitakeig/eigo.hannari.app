//! Step 08: the student's screens (Inertia props), drill and review rounds, and settings.

mod common;

use app::models::{Attempt, AttemptMode, Question, QuestionStatus, Setting, Topic, User};
use app::seeders;
use common::{admin, student};
use laravel::db::Json as DbJson;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use serde_json::{Value, json};

async fn bank(app: &Application, per_topic: usize) -> Vec<Question> {
    app.seed(seeders::topics).await;
    let mut made = Vec::new();
    for topic in Topic::query().get().await.unwrap() {
        for n in 0..per_topic {
            made.push(
                create!(Question {
                    topic_id: topic.id,
                    level: "Eiken Pre-2",
                    stem: format!("Question {n} of {} ____ here.", topic.name),
                    options: DbJson(vec!["a".to_string(), "b".into(), "c".into(), "d".into()]),
                    answer_index: 0i16,
                    explanation: "Because.",
                    status: QuestionStatus::Approved,
                })
                .await
                .unwrap(),
            );
        }
    }
    made
}

fn at(day: i64, hour: i64) -> Timestamp {
    Timestamp::from_second(1_797_174_000 + day * 86_400 + hour * 3_600).unwrap()
}

async fn round_of(app: &Application, user: &User, body: Value) -> Value {
    let response = app.post("/api/rounds").acting_as(user).json(body).await;
    response.assert_ok();
    response.json()
}

fn ids(round: &Value) -> Vec<u64> {
    round["questions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|q| q["id"].as_u64().unwrap())
        .collect()
}

async fn play(app: &Application, user: &User, round: &Value, wrong: &[u64]) {
    for id in ids(round) {
        let body =
            json!({ "round_id": round["round_id"], "question_id": id, "chosen_index": i64::from(wrong.contains(&id)) });
        app.post("/api/attempts").acting_as(user).json(body).await.assert_ok();
    }
}

#[laravel::test]
async fn home_shows_todays_summary_to_the_student_and_a_link_page_to_the_admin(app: Application) {
    bank(&app, 3).await;
    let student = student().await;
    app.get("/")
        .acting_as(&student)
        .await
        .assert_inertia()
        .component("Home")
        .equals("today.goal", 3)
        .equals("today.rounds_done", 0)
        .equals("today.has_questions", true)
        .equals("today.target_level", "");
    app.get("/")
        .acting_as(&admin().await)
        .await
        .assert_inertia()
        .component("admin/Home")
        .equals("role", "admin");
}

#[laravel::test]
async fn tower_review_round_and_settings_pages_render_for_the_student(app: Application) {
    bank(&app, 3).await;
    let student = student().await;
    app.get("/tower")
        .acting_as(&student)
        .await
        .assert_inertia()
        .component("Tower")
        .has_count("tower.topics", 12);
    app.get("/review")
        .acting_as(&student)
        .await
        .assert_inertia()
        .component("Review")
        .equals("review.due_count", 0);
    app.get("/round")
        .acting_as(&student)
        .await
        .assert_inertia()
        .component("Question");
    app.get("/settings")
        .acting_as(&student)
        .await
        .assert_inertia()
        .component("Settings")
        .equals("settings.daily_goal_rounds", 3)
        .equals("goals", json!([3, 5, 10]));
}

#[laravel::test]
async fn a_drill_round_holds_one_topic_only(app: Application) {
    let all = bank(&app, 6).await;
    let student = student().await;
    let topic = all[0].topic_id;
    let round = round_of(&app, &student, json!({ "kind": "drill", "topic_id": topic })).await;
    assert_eq!(ids(&round).len(), 5);
    for id in ids(&round) {
        assert_eq!(all.iter().find(|q| q.id == id).unwrap().topic_id, topic);
    }
}

#[laravel::test]
async fn a_drill_needs_a_topic_with_questions_and_unknown_kinds_are_refused(app: Application) {
    app.seed(seeders::topics).await;
    let student = student().await;
    let post = |body: Value| app.post("/api/rounds").acting_as(&student).json(body);
    post(json!({ "kind": "drill" })).await.assert_invalid(&["topic_id"]);
    post(json!({ "kind": "marathon" })).await.assert_invalid(&["kind"]);
    // A topic with no approved question: nothing to ask.
    let empty = Topic::query().first().await.unwrap().unwrap().id;
    post(json!({ "kind": "drill", "topic_id": empty }))
        .await
        .assert_status(409);
    // Nothing due: no review round.
    post(json!({ "kind": "review" })).await.assert_status(409);
}

#[laravel::test]
async fn a_review_round_holds_only_the_due_mistakes_and_records_review_answers(app: Application) {
    let all = bank(&app, 3).await;
    let student = student().await;
    app.travel_to(at(0, 12));
    let round = round_of(&app, &student, json!({})).await;
    let missed: Vec<u64> = ids(&round)[..2].to_vec();
    play(&app, &student, &round, &missed).await;

    // The same day nothing is due; the next day the two mistakes are.
    app.post("/api/rounds")
        .acting_as(&student)
        .json(json!({ "kind": "review" }))
        .await
        .assert_status(409);
    app.travel_to(at(1, 9));
    app.get("/review")
        .acting_as(&student)
        .await
        .assert_inertia()
        .equals("review.due_count", 2)
        .equals("review.round_size", 2)
        .has_count("review.items", 2)
        .equals("review.items.0.is_due", true)
        .equals("review.items.0.step", 1);

    let review = round_of(&app, &student, json!({ "kind": "review" })).await;
    let mut got = ids(&review);
    got.sort();
    let mut want = missed.clone();
    want.sort();
    assert_eq!(got, want);
    assert!(all.iter().filter(|q| got.contains(&q.id)).count() == 2);
    play(&app, &student, &review, &[]).await;

    let reviews = Attempt::query()
        .filter(Attempt::mode.eq(AttemptMode::Review))
        .get()
        .await
        .unwrap();
    assert_eq!(reviews.len(), 2);
    app.get("/review")
        .acting_as(&student)
        .await
        .assert_inertia()
        .equals("review.due_count", 0);
}

#[laravel::test]
async fn settings_are_saved_and_shown_on_home(app: Application) {
    bank(&app, 3).await;
    let student = student().await;
    let put = |body: Value| app.put("/settings").acting_as(&student).json(body);

    put(json!({ "daily_goal_rounds": 5, "target_level": " Eiken Pre-2 ", "exam_date": "2027-06-06" }))
        .await
        .assert_redirect();
    let saved = Setting::query().first().await.unwrap().unwrap();
    assert_eq!(
        (saved.user_id, saved.daily_goal_rounds, saved.target_level.as_str()),
        (student.id, 5, "Eiken Pre-2")
    );
    app.get("/")
        .acting_as(&student)
        .await
        .assert_inertia()
        .equals("today.goal", 5)
        .equals("today.target_level", "Eiken Pre-2")
        .equals("today.exam_date", "2027-06-06");

    // A second save updates the same row; the exam date can be cleared.
    put(json!({ "daily_goal_rounds": 10, "target_level": "", "exam_date": null }))
        .await
        .assert_redirect();
    assert_eq!(Setting::query().get().await.unwrap().len(), 1);
    app.get("/settings")
        .acting_as(&student)
        .await
        .assert_inertia()
        .equals("settings.daily_goal_rounds", 10)
        .equals("settings.exam_date", Value::Null);
}

#[laravel::test]
async fn bad_settings_are_refused(app: Application) {
    let student = student().await;
    let put = |body: Value| app.put("/settings").acting_as(&student).json(body);
    put(json!({ "daily_goal_rounds": 4 }))
        .await
        .assert_invalid(&["daily_goal_rounds"]);
    put(json!({ "daily_goal_rounds": 3, "target_level": "x".repeat(41) }))
        .await
        .assert_invalid(&["target_level"]);
    put(json!({ "daily_goal_rounds": 3, "exam_date": "2027-02-31" }))
        .await
        .assert_invalid(&["exam_date"]);
    assert!(Setting::query().get().await.unwrap().is_empty());
}

#[laravel::test]
async fn a_student_only_changes_their_own_settings(app: Application) {
    let (me, other) = (
        student().await,
        common::make_user("student2", app::models::Role::Student).await,
    );
    app.put("/settings")
        .acting_as(&me)
        .json(json!({ "daily_goal_rounds": 5 }))
        .await
        .assert_redirect();
    app.put("/settings")
        .acting_as(&other)
        .json(json!({ "daily_goal_rounds": 10 }))
        .await
        .assert_redirect();
    let mine = Setting::query()
        .filter(Setting::user_id.eq(me.id))
        .first()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(mine.daily_goal_rounds, 5);
}
