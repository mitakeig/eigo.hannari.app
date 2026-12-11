//! Step 12 over HTTP: the Saturday boss round and the student's school-test questions.

mod common;

use app::models::{Attempt, AttemptMode, DailyProgress, Question, QuestionStatus, ReviewItem, Role, Topic, User};
use app::seeders;
use common::{admin, make_user, student};
use laravel::db::Json as DbJson;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use serde_json::{Value, json};

/// Seeds the 12 topics and `per_topic` approved bank questions in each. The right answer is always 0.
async fn bank(app: &Application, per_topic: usize) {
    app.seed(seeders::topics).await;
    for topic in Topic::query().get().await.unwrap() {
        for n in 0..per_topic {
            create!(Question {
                topic_id: topic.id,
                level: "Eiken Pre-2",
                stem: format!("Bank {n} of {} ____ here.", topic.name),
                options: DbJson(vec!["a".to_string(), "b".into(), "c".into(), "d".into()]),
                answer_index: 0i16,
                explanation: "Because.",
                status: QuestionStatus::Approved,
            })
            .await
            .unwrap();
        }
    }
}

async fn post(app: &Application, user: &User, uri: &str, body: Value) -> TestResponse {
    app.post(uri).acting_as(user).json(&body).await
}

async fn get(app: &Application, user: &User, uri: &str) -> Value {
    let response = app.get(uri).acting_as(user).await;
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

async fn start(app: &Application, user: &User, kind: &str) -> Value {
    let response = post(app, user, "/api/rounds", json!({ "kind": kind })).await;
    response.assert_ok();
    response.json()
}

/// Answers every question of the round: right (0), or wrong (1) for all when `all_wrong`.
async fn play(app: &Application, user: &User, round: &Value, all_wrong: bool) -> Value {
    let mut last = Value::Null;
    for id in ids(round) {
        let body = json!({ "round_id": round["round_id"], "question_id": id, "chosen_index": i64::from(all_wrong) });
        let response = post(app, user, "/api/attempts", body).await;
        response.assert_ok();
        last = response.json();
    }
    last
}

fn at(day: i64, hour: i64) -> Timestamp {
    // Day 0 is Monday 2026-12-14 00:00 JST.
    Timestamp::from_second(1_797_174_000 + day * 86_400 + hour * 3_600).unwrap()
}

/// Two rounds of mistakes on Monday and Tuesday.
async fn a_week_of_mistakes(app: &Application, user: &User) {
    for day in [0, 1] {
        app.travel_to(at(day, 12));
        let round = start(app, user, "normal").await;
        play(app, user, &round, true).await;
    }
}

#[laravel::test]
async fn the_boss_round_is_locked_on_weekdays(app: Application) {
    bank(&app, 3).await;
    let student = student().await;
    app.travel_to(at(2, 12)); // Wednesday
    assert_eq!(get(&app, &student, "/api/today").await["boss"]["state"], "locked");
    let response = post(&app, &student, "/api/rounds", json!({ "kind": "boss" })).await;
    assert_eq!(response.status().as_u16(), 409);
}

#[laravel::test]
async fn the_saturday_boss_is_made_of_the_weeks_mistakes_and_counts_like_a_round(app: Application) {
    bank(&app, 3).await;
    let student = student().await;
    a_week_of_mistakes(&app, &student).await;
    let mistakes: Vec<u64> = Attempt::query()
        .get()
        .await
        .unwrap()
        .iter()
        .map(|a| a.question_id)
        .collect();

    app.travel_to(at(5, 10)); // Saturday
    let today = get(&app, &student, "/api/today").await;
    assert_eq!(today["boss"]["state"], "ready");

    let boss = start(&app, &student, "boss").await;
    assert_eq!(boss["mode"], "boss");
    let questions = ids(&boss);
    assert!((5..=10).contains(&questions.len()), "{questions:?}");
    assert!(
        questions.iter().all(|q| mistakes.contains(q)),
        "only questions she missed"
    );
    let mut unique = questions.clone();
    unique.sort_unstable();
    unique.dedup();
    assert_eq!(unique.len(), questions.len(), "no repeats");
    for secret in ["answer_index", "correct_index", "explanation", "is_correct"] {
        assert!(!boss.to_string().contains(secret), "the boss leaked `{secret}`");
    }

    // Resuming returns the same questions; the Home card says in progress.
    assert_eq!(ids(&start(&app, &student, "boss").await), questions);
    assert_eq!(get(&app, &student, "/api/today").await["boss"]["state"], "in_progress");

    let last = play(&app, &student, &boss, false).await;
    assert_eq!(last["round_complete"], true);
    assert_eq!(last["cleared"], true);

    // Boss answers are attempts that count (mastery, history), and the round counts for today.
    let boss_attempts = Attempt::query()
        .filter(Attempt::mode.eq(AttemptMode::Boss))
        .get()
        .await
        .unwrap();
    assert_eq!(boss_attempts.len(), questions.len());
    let progress = DailyProgress::query().get().await.unwrap();
    let today_row = progress.iter().max_by_key(|p| p.id).unwrap();
    assert_eq!(today_row.rounds_done, 1);

    // The review items that were due moved on to step 2.
    let items = ReviewItem::query().get().await.unwrap();
    assert!(items.iter().any(|i| i.step == 2));

    // Once a week: done, and a second start is refused.
    let today = get(&app, &student, "/api/today").await;
    assert_eq!(today["boss"]["state"], "done");
    assert_eq!(today["boss"]["cleared"], true);
    assert_eq!(
        post(&app, &student, "/api/rounds", json!({ "kind": "boss" }))
            .await
            .status()
            .as_u16(),
        409
    );
    app.travel_to(at(6, 10)); // Sunday: still done
    assert_eq!(get(&app, &student, "/api/today").await["boss"]["state"], "done");
}

#[laravel::test]
async fn a_failed_boss_is_not_cleared_and_the_mistakes_stay_in_review(app: Application) {
    bank(&app, 3).await;
    let student = student().await;
    a_week_of_mistakes(&app, &student).await;
    app.travel_to(at(5, 10));
    let boss = start(&app, &student, "boss").await;
    let last = play(&app, &student, &boss, true).await;
    assert_eq!(last["cleared"], false);
    let today = get(&app, &student, "/api/today").await;
    assert_eq!(today["boss"]["state"], "done");
    assert_eq!(today["boss"]["cleared"], false);
    assert!(
        ReviewItem::query()
            .filter(ReviewItem::open())
            .filter(ReviewItem::step.eq(1i16))
            .count()
            .await
            .unwrap()
            >= 5
    );
}

#[laravel::test]
async fn with_too_few_mistakes_there_is_no_boss_this_week(app: Application) {
    bank(&app, 3).await;
    let student = student().await;
    app.travel_to(at(0, 12));
    let round = start(&app, &student, "normal").await;
    // Three wrong answers in the whole week.
    let questions = ids(&round);
    for (n, id) in questions.iter().enumerate() {
        let chosen = i64::from(n < 3);
        let body = json!({ "round_id": round["round_id"], "question_id": id, "chosen_index": chosen });
        post(&app, &student, "/api/attempts", body).await.assert_ok();
    }
    app.travel_to(at(5, 10));
    assert_eq!(get(&app, &student, "/api/today").await["boss"]["state"], "not_enough");
    assert_eq!(
        post(&app, &student, "/api/rounds", json!({ "kind": "boss" }))
            .await
            .status()
            .as_u16(),
        409
    );
}

#[laravel::test]
async fn last_weeks_mistakes_only_return_as_open_reviews(app: Application) {
    bank(&app, 3).await;
    let student = student().await;
    app.travel_to(at(-3, 12)); // the Friday before
    let round = start(&app, &student, "normal").await;
    let missed = ids(&round);
    play(&app, &student, &round, true).await;
    app.travel_to(at(5, 10));
    // None of them is a mistake of this week: the boss is made of her open review items instead.
    let boss = start(&app, &student, "boss").await;
    let mut got = ids(&boss);
    let mut want = missed;
    got.sort_unstable();
    want.sort_unstable();
    assert_eq!(got, want);
}

fn school_form(stem: &str) -> Value {
    json!({
        "topic_id": 1, "stem": stem, "options": ["was", "were", "is", "has"],
        "answer_index": 0, "note": "Past, singular."
    })
}

async fn first_topic_id() -> u64 {
    Topic::query().first().await.unwrap().unwrap().id
}

async fn add_school(app: &Application, user: &User, stem: &str) -> TestResponse {
    let mut form = school_form(stem);
    form["topic_id"] = json!(first_topic_id().await);
    post(app, user, "/api/school-mistakes", form).await
}

#[laravel::test]
async fn a_school_mistake_is_private_and_comes_back_tomorrow(app: Application) {
    app.seed(seeders::topics).await;
    app.travel_to(at(0, 12));
    let (mine, other) = (student().await, make_user("student2", Role::Student).await);

    for n in 0..5 {
        let response = add_school(&app, &mine, &format!("School {n}: she ____ late.")).await;
        response.assert_ok();
    }
    // Each creates a review item at step 1, due tomorrow.
    let items = ReviewItem::query().get().await.unwrap();
    assert_eq!(items.len(), 5);
    let tomorrow = at(1, 0).as_second();
    assert!(
        items
            .iter()
            .all(|i| i.step == 1 && i.user_id == mine.id && i.due_at.as_second() == tomorrow)
    );

    // She can play them; nobody else is ever given one, and the diagnostic never uses them.
    let round = start(&app, &mine, "normal").await;
    assert_eq!(ids(&round).len(), 5);
    let response = post(&app, &other, "/api/rounds", json!({})).await;
    assert_eq!(response.status().as_u16(), 409, "no bank, and hers are not shared");
    assert_eq!(
        post(&app, &mine, "/api/diagnostic", json!({})).await.status().as_u16(),
        409
    );
    assert_eq!(get(&app, &other, "/api/today").await["has_questions"], false);
    app.get("/review").acting_as(&other).await.assert_dont_see("School 0");
}

#[laravel::test]
async fn nobody_else_can_change_or_see_a_school_mistake_and_the_admin_does_not_list_it(app: Application) {
    app.seed(seeders::topics).await;
    let (mine, other, admin) = (
        student().await,
        make_user("student2", Role::Student).await,
        admin().await,
    );
    let created = add_school(&app, &mine, "Secret: they ____ here.").await;
    created.assert_ok();
    let id = created.json()["item"]["id"].as_u64().unwrap();

    let edit = {
        let mut form = school_form("Secret: it ____ me.");
        form["topic_id"] = json!(first_topic_id().await);
        form
    };
    for who in [&other, &admin] {
        let put = app
            .put(format!("/api/school-mistakes/{id}"))
            .acting_as(who)
            .json(&edit)
            .await;
        assert_eq!(put.status().as_u16(), 404);
        let delete = app.delete(format!("/api/school-mistakes/{id}")).acting_as(who).await;
        assert_eq!(delete.status().as_u16(), 404);
    }
    // The admin's question screens treat it as missing.
    app.get(format!("/admin/questions/{id}"))
        .acting_as(&admin)
        .await
        .assert_not_found();
    app.post(format!("/admin/questions/{id}/approve"))
        .acting_as(&admin)
        .json(json!({}))
        .await
        .assert_not_found();
    let list = app.get("/admin").acting_as(&admin).await;
    list.assert_ok();
    list.assert_dont_see("Secret");
    app.get("/school").acting_as(&other).await.assert_dont_see("Secret");
    // Hers is untouched.
    assert_eq!(Question::query().get().await.unwrap().len(), 1);
}

#[laravel::test]
async fn a_school_mistake_is_checked_like_an_imported_question(app: Application) {
    app.seed(seeders::topics).await;
    let student = student().await;
    let bad = [
        add_school(&app, &student, "No blank in this sentence.").await,
        add_school(&app, &student, "Two ____ blanks ____ here.").await,
        add_school(&app, &student, &format!("{} ____", "x".repeat(301))).await,
    ];
    for response in bad {
        assert_eq!(response.status().as_u16(), 422);
    }
    let mut five = school_form("A ____ b.");
    five["topic_id"] = json!(first_topic_id().await);
    five["options"] = json!(["a", "b", "c", "d", "e"]);
    assert_eq!(
        post(&app, &student, "/api/school-mistakes", five)
            .await
            .status()
            .as_u16(),
        422
    );
    assert_eq!(Question::query().count().await.unwrap(), 0);
    assert_eq!(ReviewItem::query().count().await.unwrap(), 0);
}

#[laravel::test]
async fn editing_and_deleting_a_school_mistake_updates_her_review(app: Application) {
    app.seed(seeders::topics).await;
    let student = student().await;
    let created = add_school(&app, &student, "Old: he ____ here.").await;
    let id = created.json()["item"]["id"].as_u64().unwrap();

    let mut form = school_form("New: he ____ there.");
    form["topic_id"] = json!(first_topic_id().await);
    let put = app
        .put(format!("/api/school-mistakes/{id}"))
        .acting_as(&student)
        .json(&form)
        .await;
    put.assert_ok();
    assert_eq!(Question::find(id).await.unwrap().unwrap().stem, "New: he ____ there.");

    app.delete(format!("/api/school-mistakes/{id}"))
        .acting_as(&student)
        .await
        .assert_ok();
    assert_eq!(
        Question::find(id).await.unwrap().unwrap().status,
        QuestionStatus::Retired
    );
    assert_eq!(ReviewItem::query().filter(ReviewItem::open()).count().await.unwrap(), 0);
    app.get("/school").acting_as(&student).await.assert_dont_see("New: he");
}

#[laravel::test]
async fn she_can_keep_up_to_200_school_mistakes(app: Application) {
    app.seed(seeders::topics).await;
    let student = student().await;
    let topic_id = first_topic_id().await;
    for n in 0..200 {
        create!(Question {
            topic_id,
            level: "School test",
            stem: format!("Filler {n} ____ x."),
            options: DbJson(vec!["a".to_string(), "b".into(), "c".into(), "d".into()]),
            answer_index: 0i16,
            explanation: "e",
            status: QuestionStatus::Approved,
            source: app::models::QuestionSource::School,
            owner_user_id: Some(student.id),
        })
        .await
        .unwrap();
    }
    assert_eq!(
        add_school(&app, &student, "One more ____ here.")
            .await
            .status()
            .as_u16(),
        422
    );
}
