//! Development-only demo data. Everything here is fictional: no real names, no real study history.

use laravel::db::seeder;
use laravel::model::create;
use laravel::prelude::ToSpan;
use laravel::time::Dates;

use crate::models::{
    Attempt, AttemptMode, DailyProgress, Question, QuestionStatus, ReviewItem, Role, Setting, Topic, User,
};
use crate::timezone::tokyo_date;

/// (topic index, stem, options, answer index, explanation). Original sentences, one point each.
type Q = (usize, &'static str, [&'static str; 4], i16, &'static str);

const QUESTIONS: &[Q] = &[
    (
        0,
        "Yesterday, Mika ____ her homework before dinner.",
        ["finish", "finished", "has finished", "will finish"],
        1,
        "Past simple: 'yesterday' marks a finished time in the past.",
    ),
    (
        0,
        "Every morning, my brother ____ the dog in the park.",
        ["walks", "walked", "is walked", "walking"],
        0,
        "Present simple for a habit; 'brother' is third person singular, so add -s.",
    ),
    (
        1,
        "I ____ this song three times this week.",
        ["listen", "listened", "have listened", "am listening"],
        2,
        "Present perfect: 'this week' is not finished yet and the number of times matters.",
    ),
    (
        1,
        "She has lived in Osaka ____ 2019.",
        ["for", "since", "during", "from"],
        1,
        "'since' + a starting point; 'for' + a length of time.",
    ),
    (
        2,
        "The window ____ by a ball yesterday.",
        ["broke", "was broken", "has broken", "is breaking"],
        1,
        "Passive, past: was/were + past participle.",
    ),
    (
        2,
        "English ____ in many countries.",
        ["speaks", "is spoken", "is speaking", "spoke"],
        1,
        "Passive, present: is/are + past participle.",
    ),
    (
        3,
        "I want ____ a doctor in the future.",
        ["be", "being", "to be", "been"],
        2,
        "'want' is followed by to + base form.",
    ),
    (
        3,
        "She went to the library ____ some books.",
        ["borrow", "to borrow", "borrowing", "borrowed"],
        1,
        "To + base form can show purpose.",
    ),
    (
        4,
        "He enjoys ____ pictures of the sky.",
        ["take", "to take", "taking", "took"],
        2,
        "'enjoy' is followed by a gerund (-ing).",
    ),
    (
        4,
        "She is good at ____ the piano.",
        ["play", "playing", "to play", "played"],
        1,
        "After a preposition, use a gerund.",
    ),
    (
        5,
        "The girl ____ is singing on the stage is my cousin.",
        ["who", "which", "whose", "whom"],
        0,
        "'who' is the subject relative pronoun for a person.",
    ),
    (
        5,
        "This is the book ____ I bought last week.",
        ["who", "which", "where", "whose"],
        1,
        "'which' refers to a thing; it is the object of 'bought'.",
    ),
    (
        6,
        "If it ____ tomorrow, we will stay home.",
        ["rains", "will rain", "rained", "rain"],
        0,
        "Real condition: present simple in the if-clause, will in the main clause.",
    ),
    (
        6,
        "If I were you, I ____ more.",
        ["will study", "would study", "studied", "study"],
        1,
        "Unreal present: if + past, would + base form.",
    ),
    (
        7,
        "This bag is ____ than that one.",
        ["heavy", "heavier", "heaviest", "more heavy"],
        1,
        "Short adjectives ending in -y: heavy → heavier.",
    ),
    (
        7,
        "Mt. Fuji is the ____ mountain in Japan.",
        ["high", "higher", "highest", "most high"],
        2,
        "'the' + superlative: highest.",
    ),
    (
        8,
        "You ____ run in the library. It is against the rules.",
        ["must", "may", "must not", "can"],
        2,
        "'must not' = it is forbidden.",
    ),
    (
        8,
        "It is getting cold. You ____ take a coat.",
        ["should", "would be", "did", "are"],
        0,
        "'should' gives advice.",
    ),
    (
        9,
        "Ken said, 'I am busy.' → Ken said that he ____ busy.",
        ["is", "was", "be", "were"],
        1,
        "Reported speech moves the verb back: am → was.",
    ),
    (
        9,
        "She asked me, 'Where do you live?' → She asked me where I ____.",
        ["live", "lived", "do live", "living"],
        1,
        "In a reported question the word order is normal and the verb moves back.",
    ),
    (
        10,
        "The boy ____ on the bench is my brother.",
        ["sit", "sat", "sitting", "sits"],
        2,
        "A present participle can describe a noun: the boy sitting on the bench.",
    ),
    (
        10,
        "I was ____ by the news.",
        ["surprise", "surprising", "surprised", "surprises"],
        2,
        "A person who feels the surprise: surprised.",
    ),
    (
        11,
        "The concert starts ____ seven o'clock.",
        ["in", "at", "on", "by"],
        1,
        "'at' + a clock time.",
    ),
    (
        11,
        "We will meet ____ Sunday.",
        ["in", "at", "on", "to"],
        2,
        "'on' + a day of the week.",
    ),
];

/// Seeds a demo student and admin, questions of every status, a week of answers, review items and
/// daily progress. Refuses to run in production. Run again does nothing once the demo users exist.
#[seeder]
pub async fn dev_data() -> laravel::Result<()> {
    use laravel::config::app::Environment;
    if !matches!(laravel::config().app.env, Environment::Local | Environment::Testing) {
        return Err(laravel::Error::msg(
            "dev_data is for local development only and refuses to run in this environment",
        ));
    }

    super::topics().await?;

    if User::query()
        .filter(User::email.eq("student@example.test"))
        .exists()
        .await?
    {
        return Ok(());
    }

    let student = create!(User {
        name: "Demo Student",
        email: "student@example.test",
        role: Role::Student,
        password: "password",
    })
    .await?;
    create!(User {
        name: "Demo Admin",
        email: "admin@example.test",
        role: Role::Admin,
        password: "password",
    })
    .await?;

    create!(Setting {
        user_id: student.id,
        daily_goal_rounds: 3i16,
        target_level: "Eiken Pre-2"
    })
    .await?;

    let topics = Topic::query().order_by(Topic::sort_order.asc()).get().await?;

    let mut questions = Vec::new();
    for (n, (topic, stem, options, answer, explanation)) in QUESTIONS.iter().enumerate() {
        let options: Vec<String> = options.iter().map(|o| o.to_string()).collect();
        let question = create!(Question {
            topic_id: topics[*topic].id,
            level: "Eiken Pre-2",
            stem: *stem,
            options: laravel::db::Json(options),
            answer_index: *answer,
            explanation: *explanation,
            status: QuestionStatus::Approved,
            batch: "dev-demo",
            external_id: format!("q{}", n + 1),
        })
        .await?;
        questions.push(question);
    }

    // One draft and one retired question: the student must never receive them.
    for (status, id) in [(QuestionStatus::Draft, "draft1"), (QuestionStatus::Retired, "retired1")] {
        create!(Question {
            topic_id: topics[0].id,
            level: "Eiken Pre-2",
            stem: "Last weekend, we ____ to the zoo.",
            options: laravel::db::Json(vec!["go".to_string(), "went".into(), "gone".into(), "going".into()]),
            answer_index: 1i16,
            explanation: "Past simple of 'go' is 'went'.",
            status,
            batch: "dev-demo",
            external_id: id,
        })
        .await?;
    }

    // A week of answers (today and 6 days back; day 3 back is a rest day). Five questions a day,
    // some wrong on purpose so that the topics differ in mastery.
    let now = laravel::now();
    for days_back in 0..7i64 {
        if days_back == 3 {
            continue;
        }
        let at = now.minus(days_back.days());
        let mut correct = 0;
        for k in 0..5usize {
            let q = &questions[((days_back as usize) * 5 + k) % questions.len()];
            let wrong = (days_back as usize + k).is_multiple_of(3);
            let chosen = if wrong {
                (q.answer_index + 1) % 4
            } else {
                q.answer_index
            };
            if !wrong {
                correct += 1;
            }
            create!(Attempt {
                user_id: student.id,
                question_id: q.id,
                chosen_index: chosen,
                is_correct: !wrong,
                mode: AttemptMode::Round,
                answered_at: at.timestamp(),
                ms_taken: 4000i32 + (k as i32) * 700,
            })
            .await?;
        }
        create!(DailyProgress {
            user_id: student.id,
            date: tokyo_date(&at.timestamp()),
            rounds_done: 1i32,
            questions_done: 5i32,
            correct_count: correct,
        })
        .await?;
    }

    // Review items: one due now (step 1), one later (step 2), one graduated.
    for (i, (step, due_in_days, graduated)) in [(1i16, 0i64, false), (2, 2, false), (4, -3, true)]
        .into_iter()
        .enumerate()
    {
        let due = now.plus(due_in_days.days()).timestamp();
        create!(ReviewItem {
            user_id: student.id,
            question_id: questions[i].id,
            step,
            due_at: due,
            graduated_at: if graduated { Some(now.timestamp()) } else { None },
        })
        .await?;
    }

    Ok(())
}
