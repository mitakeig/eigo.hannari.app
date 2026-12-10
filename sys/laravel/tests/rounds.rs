//! Step 07 over HTTP: rounds, answers, the review queue, today's summary and the tower.

mod common;

use app::models::{Attempt, AttemptMode, DailyProgress, Question, QuestionStatus, ReviewItem, Round, Topic, User};
use app::seeders;
use common::{make_user, student};
use laravel::db::Json as DbJson;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use serde_json::{Value, json};

/// Seeds the 12 topics and `per_topic` questions in each, with the given status. The right answer is always 0.
async fn bank(app: &Application, per_topic: usize, status: QuestionStatus) -> Vec<Question> {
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
                    status,
                })
                .await
                .unwrap(),
            );
        }
    }
    made
}

async fn post(app: &Application, user: &User, uri: &str, body: Value) -> TestResponse {
    app.post(uri).acting_as(user).json(&body).await
}

async fn get(app: &Application, user: &User, uri: &str) -> Value {
    let response = app.get(uri).acting_as(user).await;
    response.assert_ok();
    response.json()
}

async fn start(app: &Application, user: &User) -> Value {
    let response = post(app, user, "/api/rounds", json!({})).await;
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

async fn answer(app: &Application, user: &User, round: &Value, question_id: u64, chosen: i64) -> Value {
    let body = json!({ "round_id": round["round_id"], "question_id": question_id, "chosen_index": chosen });
    let response = post(app, user, "/api/attempts", body).await;
    response.assert_ok();
    response.json()
}

/// Answers a whole round: right (0) except for the questions listed in `wrong`.
async fn play(app: &Application, user: &User, round: &Value, wrong: &[u64]) -> Value {
    let mut last = Value::Null;
    for id in ids(round) {
        last = answer(app, user, round, id, i64::from(wrong.contains(&id))).await;
    }
    last
}

fn at(day: i64, hour: i64) -> Timestamp {
    // Day 0 is 2026-12-14 00:00 JST.
    Timestamp::from_second(1_797_174_000 + day * 86_400 + hour * 3_600).unwrap()
}

#[laravel::test]
async fn a_round_never_shows_the_answer_until_it_is_recorded(app: Application) {
    bank(&app, 3, QuestionStatus::Approved).await;
    let student = student().await;
    let round = start(&app, &student).await;

    assert_eq!(ids(&round).len(), 5);
    let text = round.to_string();
    for secret in ["answer_index", "correct_index", "explanation", "is_correct"] {
        assert!(!text.contains(secret), "the round leaked `{secret}`: {text}");
    }

    let first = ids(&round)[0];
    let result = answer(&app, &student, &round, first, 1).await;
    assert_eq!(result["is_correct"], false);
    assert_eq!(result["correct_index"], 0);
    assert_eq!(result["explanation"], "Because.");
}

#[laravel::test]
async fn a_full_round_updates_progress_review_and_tower(app: Application) {
    app.travel_to(at(0, 12));
    bank(&app, 3, QuestionStatus::Approved).await;
    let student = student().await;
    let round = start(&app, &student).await;
    let wrong: Vec<u64> = ids(&round)[3..].to_vec(); // the last two are answered wrongly

    let last = play(&app, &student, &round, &wrong).await;
    assert_eq!(last["round_complete"], true);
    assert_eq!((last["answered"].as_u64(), last["total"].as_u64()), (Some(5), Some(5)));

    let attempts = Attempt::query().get().await.unwrap();
    assert_eq!(attempts.len(), 5);
    assert_eq!(attempts.iter().filter(|a| a.is_correct).count(), 3);
    assert!(attempts.iter().all(|a| a.user_id == student.id));

    let progress = DailyProgress::query().get().await.unwrap();
    assert_eq!(progress.len(), 1);
    assert_eq!(
        (
            progress[0].rounds_done,
            progress[0].questions_done,
            progress[0].correct_count
        ),
        (1, 5, 3)
    );

    // The two wrong answers are due tomorrow, not today.
    let items = ReviewItem::query().get().await.unwrap();
    assert_eq!(items.len(), 2);
    assert!(items.iter().all(|i| i.step == 1 && wrong.contains(&i.question_id)));

    let today = get(&app, &student, "/api/today").await;
    assert_eq!(today["rounds_done"], 1);
    assert_eq!(today["streak_days"], 1);
    assert_eq!(today["done_today"], true);
    assert_eq!(today["due_reviews"], 0);
    assert!(today["open_round"].is_null());
    assert_eq!(today["date"], "2026-12-14");

    let tower = get(&app, &student, "/api/tower").await;
    assert_eq!(tower["topics"].as_array().unwrap().len(), 12);
    let total: u64 = tower["topics"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["attempts"].as_u64().unwrap())
        .sum();
    assert_eq!(total, 5);
    // Fewer than 5 answers in every topic: not measured, never 0%.
    assert!(
        tower["topics"]
            .as_array()
            .unwrap()
            .iter()
            .all(|t| t["status"] == "not_measured" && t["percent"].is_null())
    );
    assert_eq!(tower["weeks"].as_array().unwrap().len(), 4);
    assert_eq!(tower["weeks"][3]["attempts"], 5);
    assert_eq!(tower["weeks"][3]["percent"], 60);
    assert!(tower["weeks"][0]["percent"].is_null());

    // Tomorrow the two are due.
    app.travel_to(at(1, 9));
    let due = get(&app, &student, "/api/review/due").await;
    assert_eq!(due["count"], 2);
    assert!(!due.to_string().contains("correct"));
}

#[laravel::test]
async fn an_unfinished_round_is_resumed_with_the_same_questions(app: Application) {
    bank(&app, 3, QuestionStatus::Approved).await;
    let student = student().await;
    let round = start(&app, &student).await;
    let first = ids(&round)[0];
    answer(&app, &student, &round, first, 0).await;

    let again = start(&app, &student).await;
    assert_eq!(again["round_id"], round["round_id"]);
    assert_eq!(ids(&again), ids(&round));
    assert_eq!(again["answered"], 1);
    assert_eq!(Round::query().get().await.unwrap().len(), 1);

    let today = get(&app, &student, "/api/today").await;
    assert_eq!(today["open_round"]["answered"], 1);
    assert_eq!(today["rounds_done"], 0);
}

#[laravel::test]
async fn sending_an_answer_twice_records_it_once(app: Application) {
    bank(&app, 3, QuestionStatus::Approved).await;
    let student = student().await;
    let round = start(&app, &student).await;
    let first = ids(&round)[0];

    let one = answer(&app, &student, &round, first, 1).await;
    // A resend, even with a different choice, returns the first result and changes nothing.
    let two = answer(&app, &student, &round, first, 0).await;
    assert_eq!(one["repeated"], false);
    assert_eq!(two["repeated"], true);
    assert_eq!(two["is_correct"], false);
    assert_eq!(two["chosen_index"], 1);

    assert_eq!(Attempt::query().get().await.unwrap().len(), 1);
    let progress = DailyProgress::query().get().await.unwrap();
    assert_eq!(progress[0].questions_done, 1);
    assert_eq!(ReviewItem::query().get().await.unwrap().len(), 1);
}

#[laravel::test]
async fn a_round_is_counted_once_even_if_the_last_answer_is_resent(app: Application) {
    bank(&app, 3, QuestionStatus::Approved).await;
    let student = student().await;
    let round = start(&app, &student).await;
    let last = *ids(&round).last().unwrap();
    play(&app, &student, &round, &[]).await;
    answer(&app, &student, &round, last, 0).await;
    assert_eq!(DailyProgress::query().get().await.unwrap()[0].rounds_done, 1);
}

#[laravel::test]
async fn another_students_round_cannot_be_answered(app: Application) {
    bank(&app, 3, QuestionStatus::Approved).await;
    let (mine, other) = (student().await, make_user("student2", app::models::Role::Student).await);
    let round = start(&app, &mine).await;
    let first = ids(&round)[0];

    let body = json!({ "round_id": round["round_id"], "question_id": first, "chosen_index": 0 });
    post(&app, &other, "/api/attempts", body).await.assert_not_found();
    assert!(Attempt::query().get().await.unwrap().is_empty());

    // And a made-up round id looks the same.
    let body = json!({ "round_id": 999_999, "question_id": first, "chosen_index": 0 });
    post(&app, &mine, "/api/attempts", body).await.assert_not_found();
}

#[laravel::test]
async fn a_question_outside_the_round_is_refused(app: Application) {
    let all = bank(&app, 3, QuestionStatus::Approved).await;
    let student = student().await;
    let round = start(&app, &student).await;
    let outside = all.iter().find(|q| !ids(&round).contains(&q.id)).unwrap();

    let body = json!({ "round_id": round["round_id"], "question_id": outside.id, "chosen_index": 0 });
    post(&app, &student, "/api/attempts", body).await.assert_unprocessable();
    assert!(Attempt::query().get().await.unwrap().is_empty());
}

#[laravel::test]
async fn a_bad_choice_is_refused(app: Application) {
    bank(&app, 3, QuestionStatus::Approved).await;
    let student = student().await;
    let round = start(&app, &student).await;
    let first = ids(&round)[0];
    for chosen in [-1, 4] {
        let body = json!({ "round_id": round["round_id"], "question_id": first, "chosen_index": chosen });
        post(&app, &student, "/api/attempts", body)
            .await
            .assert_invalid(&["chosen_index"]);
    }
    assert!(Attempt::query().get().await.unwrap().is_empty());
}

#[laravel::test]
async fn drafts_and_retired_questions_never_reach_a_round(app: Application) {
    // 12 approved questions (one per topic), plus drafts and retired ones everywhere.
    let approved = bank(&app, 1, QuestionStatus::Approved).await;
    let topic = approved[0].topic_id;
    for status in [QuestionStatus::Draft, QuestionStatus::Retired] {
        for _ in 0..5 {
            create!(Question {
                topic_id: topic,
                level: "Eiken Pre-2",
                stem: "Not for students ____ .",
                options: DbJson(vec!["a".to_string(), "b".into(), "c".into(), "d".into()]),
                answer_index: 0i16,
                explanation: "x",
                status,
            })
            .await
            .unwrap();
        }
    }
    let student = student().await;
    let allowed: Vec<u64> = approved.iter().map(|q| q.id).collect();
    for _ in 0..3 {
        let round = start(&app, &student).await;
        assert!(ids(&round).iter().all(|id| allowed.contains(id)), "{round}");
        play(&app, &student, &round, &[]).await;
    }
    let diagnostic = post(&app, &student, "/api/diagnostic", json!({})).await.json();
    assert!(ids(&diagnostic).iter().all(|id| allowed.contains(id)));
}

#[laravel::test]
async fn with_few_questions_the_round_is_shorter_and_with_none_it_says_so(app: Application) {
    app.seed(seeders::topics).await;
    let student = student().await;
    post(&app, &student, "/api/rounds", json!({})).await.assert_status(409);

    // Only drafts: still nothing for the student.
    bank(&app, 1, QuestionStatus::Draft).await;
    post(&app, &student, "/api/rounds", json!({})).await.assert_status(409);

    let some = Question::query().limit(3).get().await.unwrap();
    for mut q in some {
        laravel::model::update!(q {
            status: QuestionStatus::Approved
        })
        .await
        .unwrap();
    }
    let round = start(&app, &student).await;
    assert_eq!(ids(&round).len(), 3);
    let last = play(&app, &student, &round, &[]).await;
    assert_eq!(last["round_complete"], true);
}

#[laravel::test]
async fn the_diagnostic_has_30_questions_and_counts_toward_mastery_but_not_rounds(app: Application) {
    bank(&app, 3, QuestionStatus::Approved).await;
    let student = student().await;
    let response = post(&app, &student, "/api/diagnostic", json!({})).await;
    response.assert_ok();
    let diagnostic: Value = response.json();
    assert_eq!(ids(&diagnostic).len(), 30);

    let all = Question::query().get().await.unwrap();
    let mut per_topic = std::collections::HashMap::new();
    for id in ids(&diagnostic) {
        let topic = all.iter().find(|q| q.id == id).unwrap().topic_id;
        *per_topic.entry(topic).or_insert(0) += 1;
    }
    assert_eq!(per_topic.len(), 12);
    assert!(per_topic.values().all(|n| (2..=4).contains(n)), "{per_topic:?}");

    let last = play(&app, &student, &diagnostic, &[]).await;
    assert_eq!(last["round_complete"], true);
    let attempts = Attempt::query().get().await.unwrap();
    assert_eq!(attempts.len(), 30);
    assert!(attempts.iter().all(|a| a.mode == AttemptMode::Diagnostic));
    // It does not count as a finished round (the goal and the streak are about rounds).
    assert_eq!(DailyProgress::query().get().await.unwrap()[0].rounds_done, 0);
    let tower = get(&app, &student, "/api/tower").await;
    let total: u64 = tower["topics"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["attempts"].as_u64().unwrap())
        .sum();
    assert_eq!(total, 30);
}

#[laravel::test]
async fn a_wrong_answer_comes_back_after_1_3_7_and_14_days(app: Application) {
    // Exactly five approved questions, so every round holds all of them.
    app.seed(seeders::topics).await;
    let topic = Topic::query().first().await.unwrap().unwrap();
    let mut all = Vec::new();
    for n in 0..5 {
        all.push(
            create!(Question {
                topic_id: topic.id,
                level: "Eiken Pre-2",
                stem: format!("Question {n} ____ ."),
                options: DbJson(vec!["a".to_string(), "b".into(), "c".into(), "d".into()]),
                answer_index: 0i16,
                explanation: "x",
                status: QuestionStatus::Approved,
            })
            .await
            .unwrap(),
        );
    }
    let hard = all[0].id;
    let student = student().await;
    let item = || async { ReviewItem::query().first().await.unwrap().unwrap() };
    let due_day = |item: &ReviewItem| (item.due_at.as_second() - at(0, 0).as_second()) / 86_400;

    // Day 0: answered wrongly → step 1, due the next day.
    app.travel_to(at(0, 12));
    let round = start(&app, &student).await;
    play(&app, &student, &round, &[hard]).await;
    let first = item().await;
    assert_eq!((first.step, due_day(&first)), (1, 1));

    // Right on each due day: the gap grows 3, 7, 14 days, then the item graduates.
    let mut day = 1;
    for (expected_step, expected_due) in [(2, 4), (3, 11), (4, 25)] {
        app.travel_to(at(day, 8));
        assert_eq!(
            get(&app, &student, "/api/review/due").await["count"],
            1,
            "due on day {day}"
        );
        // Not due before its day.
        app.travel_to(at(day - 1, 23));
        assert_eq!(
            get(&app, &student, "/api/review/due").await["count"],
            0,
            "not due yet on day {}",
            day - 1
        );
        app.travel_to(at(day, 8));

        let round = start(&app, &student).await;
        play(&app, &student, &round, &[]).await;
        let now = item().await;
        assert_eq!(
            (now.step, due_day(&now)),
            (expected_step, expected_due),
            "after day {day}"
        );
        day = expected_due;
    }

    // Day 25: right once more → graduated, and it no longer comes back.
    app.travel_to(at(day, 8));
    let round = start(&app, &student).await;
    play(&app, &student, &round, &[]).await;
    assert!(item().await.graduated_at.is_some());
    app.travel_to(at(day + 30, 8));
    assert_eq!(get(&app, &student, "/api/review/due").await["count"], 0);

    // The review answers were recorded as review answers.
    let reviews = Attempt::query()
        .filter(Attempt::mode.eq(AttemptMode::Review))
        .get()
        .await
        .unwrap();
    assert_eq!(reviews.len(), 4);
    assert!(reviews.iter().all(|a| a.question_id == hard));
}

#[laravel::test]
async fn a_wrong_answer_in_review_starts_the_steps_over(app: Application) {
    app.seed(seeders::topics).await;
    let topic = Topic::query().first().await.unwrap().unwrap();
    let mut all = Vec::new();
    for n in 0..5 {
        all.push(
            create!(Question {
                topic_id: topic.id,
                level: "Eiken Pre-2",
                stem: format!("Question {n} ____ ."),
                options: DbJson(vec!["a".to_string(), "b".into(), "c".into(), "d".into()]),
                answer_index: 0i16,
                explanation: "x",
                status: QuestionStatus::Approved,
            })
            .await
            .unwrap(),
        );
    }
    let hard = all[0].id;
    let student = student().await;
    app.travel_to(at(0, 12));
    play(&app, &student, &start(&app, &student).await, &[hard]).await;
    app.travel_to(at(1, 12));
    play(&app, &student, &start(&app, &student).await, &[]).await; // step 2, due day 4
    app.travel_to(at(4, 12));
    play(&app, &student, &start(&app, &student).await, &[hard]).await; // wrong again

    let item = ReviewItem::query().first().await.unwrap().unwrap();
    assert_eq!(item.step, 1);
    assert_eq!((item.due_at.as_second() - at(0, 0).as_second()) / 86_400, 5);
    assert_eq!(ReviewItem::query().get().await.unwrap().len(), 1, "still one open item");
}

#[laravel::test]
async fn the_streak_grows_over_days_and_rest_days_show_in_today(app: Application) {
    bank(&app, 3, QuestionStatus::Approved).await;
    let student = student().await;
    for day in [0, 1, 3] {
        // Day 2 is skipped: one rest day in 7 is forgiven.
        app.travel_to(at(day, 10));
        play(&app, &student, &start(&app, &student).await, &[]).await;
    }
    let today = get(&app, &student, "/api/today").await;
    assert_eq!(today["streak_days"], 3);
    app.travel_to(at(4, 8)); // today not played yet: the streak is still alive
    let today = get(&app, &student, "/api/today").await;
    assert_eq!(
        (today["streak_days"].as_u64(), today["done_today"].as_bool()),
        (Some(3), Some(false))
    );
}

#[laravel::test]
async fn a_post_without_the_csrf_token_from_another_site_is_refused(app: Application) {
    bank(&app, 3, QuestionStatus::Approved).await;
    let student = student().await;
    let response = app
        .post("/api/rounds")
        .acting_as(&student)
        .header("sec-fetch-site", "cross-site")
        .json(json!({}))
        .await;
    response.assert_forbidden();
    assert!(Round::query().get().await.unwrap().is_empty());
}

#[laravel::test]
async fn the_admin_has_no_study_api(app: Application) {
    bank(&app, 3, QuestionStatus::Approved).await;
    let admin = common::admin().await;
    app.get("/api/today").acting_as(&admin).await.assert_not_found();
    post(&app, &admin, "/api/rounds", json!({})).await.assert_not_found();
}

#[laravel::test]
async fn api_responses_are_never_cached(app: Application) {
    let student = student().await;
    let response = app.get("/api/today").acting_as(&student).await;
    response.assert_header("cache-control", "no-store");
}
