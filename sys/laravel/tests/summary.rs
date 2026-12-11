//! Step 13: the weekly summary. The student and the admin get the same numbers; nothing in it
//! reveals a question, and another student's answers never mix in.

mod common;

use app::models::{Question, QuestionStatus, Role, Topic, User};
use app::seeders;
use common::{admin, make_user, student};
use laravel::db::Json as DbJson;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use serde_json::{Value, json};

async fn bank(app: &Application, per_topic: usize) {
    app.seed(seeders::topics).await;
    for topic in Topic::query().get().await.unwrap() {
        for n in 0..per_topic {
            create!(Question {
                topic_id: topic.id,
                level: "Eiken Pre-2",
                stem: format!("UniqueStem{n} of {} ____ here.", topic.name),
                options: DbJson(vec!["a".to_string(), "b".into(), "c".into(), "d".into()]),
                answer_index: 0i16,
                explanation: "UniqueExplanation",
                status: QuestionStatus::Approved,
            })
            .await
            .unwrap();
        }
    }
}

fn at(day: i64, hour: i64) -> Timestamp {
    // Day 0 is Monday 2026-12-14 00:00 JST.
    Timestamp::from_second(1_797_174_000 + day * 86_400 + hour * 3_600).unwrap()
}

/// Plays one whole round as `user`: the first `wrong` answers wrong, the rest right.
async fn round(app: &Application, user: &User, wrong: usize) {
    let response = app.post("/api/rounds").acting_as(user).json(json!({})).await;
    response.assert_ok();
    let round: Value = response.json();
    for (n, q) in round["questions"].as_array().unwrap().iter().enumerate() {
        let body = json!({
            "round_id": round["round_id"], "question_id": q["id"], "chosen_index": i64::from(n < wrong)
        });
        app.post("/api/attempts").acting_as(user).json(&body).await.assert_ok();
    }
}

async fn summary(app: &Application, user: &User, uri: &str) -> Value {
    let response = app.get(uri).acting_as(user).await;
    response.assert_ok();
    response
        .assert_inertia()
        .component("Summary")
        .prop("summary")
        .cloned()
        .unwrap()
}

#[laravel::test]
async fn an_empty_week_still_renders(app: Application) {
    bank(&app, 2).await;
    let student = student().await;
    app.travel_to(at(2, 12));
    let s = summary(&app, &student, "/summary").await;
    assert_eq!(
        (
            s["questions"].as_u64(),
            s["days_active"].as_u64(),
            s["rounds_done"].as_u64()
        ),
        (Some(0), Some(0), Some(0))
    );
    assert!(s["percent"].is_null() && s["change"].is_null());
    assert_eq!(s["first_date"], "2026-12-14");
    assert_eq!(s["last_date"], "2026-12-20");
    assert_eq!(s["next_step"]["kind"], "start");
    assert!(s["next_week"].is_null());
}

#[laravel::test]
async fn the_student_and_the_admin_see_identical_numbers(app: Application) {
    bank(&app, 3).await;
    let (student, admin) = (student().await, admin().await);
    app.travel_to(at(0, 12));
    round(&app, &student, 2).await;
    app.travel_to(at(2, 12));
    round(&app, &student, 0).await;

    for uri in ["/summary", "/summary?week=2026-12-16"] {
        let mine = summary(&app, &student, uri).await;
        let theirs = summary(&app, &admin, &uri.replace("/summary", "/admin/summary")).await;
        assert_eq!(mine, theirs, "{uri}");
    }
    let s = summary(&app, &student, "/summary").await;
    assert_eq!(s["questions"], 10);
    assert_eq!(s["correct"], 8);
    assert_eq!(s["percent"], 80);
    assert_eq!(s["days_active"], 2);
    assert_eq!(s["rounds_done"], 2);

    // Same viewer line aside, the page tells which side is looking.
    let page = app.get("/admin/summary").acting_as(&admin).await;
    page.assert_inertia().equals("viewer", "admin");
    app.get("/summary")
        .acting_as(&student)
        .await
        .assert_inertia()
        .equals("viewer", "student");
}

#[laravel::test]
async fn the_week_boundary_is_monday_midnight_in_tokyo(app: Application) {
    bank(&app, 3).await;
    let student = student().await;
    app.travel_to(at(-1, 23)); // Sunday 23:00, the week before
    round(&app, &student, 0).await;
    app.travel_to(at(0, 0)); // Monday 00:00
    round(&app, &student, 0).await;

    let this = summary(&app, &student, "/summary").await;
    assert_eq!(
        (this["questions"].as_u64(), this["days_active"].as_u64()),
        (Some(5), Some(1))
    );
    let before = summary(&app, &student, "/summary?week=2026-12-07").await;
    assert_eq!(before["questions"], 5);
    assert_eq!(before["first_date"], "2026-12-07");
    assert_eq!(before["is_current"], false);
    assert_eq!(this["change"], 0, "both weeks were 100%");
}

#[laravel::test]
async fn a_strange_or_out_of_range_week_shows_this_week(app: Application) {
    bank(&app, 2).await;
    let student = student().await;
    app.travel_to(at(1, 12));
    for week in ["nonsense", "2030-01-01", "2020-01-01", ""] {
        let s = summary(&app, &student, &format!("/summary?week={week}")).await;
        assert_eq!(s["first_date"], "2026-12-14", "{week}");
    }
}

#[laravel::test]
async fn another_students_answers_never_mix_in(app: Application) {
    bank(&app, 3).await;
    let (mine, other, admin) = (
        student().await,
        make_user("student2", Role::Student).await,
        admin().await,
    );
    app.travel_to(at(1, 12));
    round(&app, &other, 5).await;
    let s = summary(&app, &mine, "/summary").await;
    assert_eq!(s["questions"], 0);
    // The admin's page is the one student's: the first student account.
    let s = summary(&app, &admin, "/admin/summary").await;
    assert!(s["questions"].as_u64().is_some());
}

#[laravel::test]
async fn it_holds_counts_only_never_a_question_or_a_time(app: Application) {
    bank(&app, 3).await;
    let (student, admin) = (student().await, admin().await);
    app.travel_to(at(1, 12));
    round(&app, &student, 3).await;
    for (user, uri) in [(&student, "/summary"), (&admin, "/admin/summary")] {
        let response = app.get(uri).acting_as(user).await;
        response.assert_ok();
        for secret in [
            "UniqueStem",
            "UniqueExplanation",
            "chosen_index",
            "answered_at",
            "ms_taken",
            "stem",
            "rank",
        ] {
            response.assert_dont_see(secret);
        }
    }
}

#[laravel::test]
async fn a_guest_is_sent_to_login_and_the_wrong_role_gets_404(app: Application) {
    let (student, admin) = (student().await, admin().await);
    app.get("/summary").await.assert_redirect_to("/login");
    app.get("/admin/summary").await.assert_redirect_to("/login");
    app.get("/admin/summary").acting_as(&student).await.assert_not_found();
    app.get("/summary").acting_as(&admin).await.assert_not_found();
}
