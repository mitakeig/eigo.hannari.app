//! The student's school-test mistakes (Step 12): a page and a small JSON API. Only the signed-in
//! student's own questions are read or changed; another id answers 404.

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::{Value, json};

use crate::actions::school::{self, Entry, Saved};
use crate::learning::day::Day;
use crate::models::{Question, Topic, User};

pub async fn show(user: Authenticated<User>) -> laravel::Result<Page> {
    let topics = Topic::query().order_by(Topic::sort_order.asc()).get().await?;
    Ok(inertia::render(
        "School",
        props! {
            "items" => &school::list(user.id).await?,
            "topics" => &topics.iter().map(|t| json!({ "id": t.id, "name": t.name })).collect::<Vec<_>>(),
            "limits" => json!({
                "items": school::MAX_ITEMS, "stem": school::MAX_STEM,
                "option": school::MAX_OPTION, "note": school::MAX_NOTE,
            }),
        },
    ))
}

#[laravel::input]
#[validate(anyone)]
pub struct SchoolForm {
    topic_id: u64,
    stem: String,
    options: Vec<String>,
    answer_index: i16,
    note: Option<String>,
}

impl From<SchoolForm> for Entry {
    fn from(f: SchoolForm) -> Entry {
        Entry {
            topic_id: f.topic_id,
            stem: f.stem,
            options: f.options,
            answer_index: f.answer_index,
            note: f.note,
        }
    }
}

fn reject(field: &'static str, message: String) -> laravel::Result<Json<Value>> {
    match field {
        "topic_id" => invalid!(topic_id => message),
        "options" => invalid!(options => message),
        "answer_index" => invalid!(answer_index => message),
        "note" => invalid!(note => message),
        _ => invalid!(stem => message),
    }
}

pub async fn create(user: Authenticated<User>, Valid(form): Valid<SchoolForm>) -> laravel::Result<Json<Value>> {
    let today = Day::from_unix_seconds(laravel::now().timestamp().as_second());
    match school::create(user.id, form.into(), today).await? {
        Saved::Ok(item) => Ok(Json(json!({ "item": item }))),
        Saved::Invalid((field, message)) => reject(field, message),
        Saved::TooMany => {
            invalid!(stem => format!("You can keep up to {} questions. Delete one first.", school::MAX_ITEMS))
        }
    }
}

pub async fn update(
    user: Authenticated<User>,
    question: Question,
    Valid(form): Valid<SchoolForm>,
) -> laravel::Result<Json<Value>> {
    match school::edit(user.id, question.id, form.into()).await? {
        None => laravel::abort!(404),
        Some(Ok(item)) => Ok(Json(json!({ "item": item }))),
        Some(Err((field, message))) => reject(field, message),
    }
}

pub async fn destroy(user: Authenticated<User>, question: Question) -> laravel::Result<Json<Value>> {
    if !school::remove(user.id, question.id).await? {
        laravel::abort!(404);
    }
    Ok(Json(json!({ "deleted": true })))
}
