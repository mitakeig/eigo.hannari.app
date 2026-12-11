//! The student's other screens: Tower, Review, the round (Question) and Settings. Everything is read
//! for the signed-in student only; no user id comes from the request.

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::invalid;

use crate::actions::rounds::{self, GOALS};
use crate::models::User;

pub async fn tower(user: Authenticated<User>) -> laravel::Result<Page> {
    let tower = rounds::tower(user.id).await?;
    Ok(inertia::render("Tower", props! { "tower" => &tower }))
}

pub async fn review(user: Authenticated<User>) -> laravel::Result<Page> {
    let review = rounds::review_overview(user.id).await?;
    Ok(inertia::render("Review", props! { "review" => &review }))
}

/// The Question screen. The page itself carries no questions: it starts or resumes the round through
/// the JSON API (so a reload returns to the same questions).
pub async fn round() -> Page {
    inertia::render("Question", props! {})
}

pub async fn settings(user: Authenticated<User>) -> laravel::Result<Page> {
    let preferences = rounds::preferences(user.id).await?;
    Ok(inertia::render(
        "Settings",
        props! { "settings" => &preferences, "goals" => &GOALS },
    ))
}

/// Step 15: photos and reward cards. The page carries no data: the photos live only in the
/// student's browser (IndexedDB) and the server has no route that receives an image.
pub async fn personalize() -> Page {
    inertia::render("Personalize", props! {})
}

#[laravel::input]
#[validate(anyone)]
pub struct SettingsForm {
    daily_goal_rounds: i16,
    target_level: Option<String>,
    exam_date: Option<Date>,
}

pub async fn update_settings(user: Authenticated<User>, Valid(form): Valid<SettingsForm>) -> laravel::Result<Redirect> {
    if !GOALS.contains(&form.daily_goal_rounds) {
        invalid!(daily_goal_rounds => "Choose 3, 5 or 10 rounds.");
    }
    let level = form.target_level.unwrap_or_default().trim().to_string();
    if level.chars().count() > 40 {
        invalid!(target_level => "Keep the level under 40 characters.");
    }
    rounds::save_preferences(user.id, form.daily_goal_rounds, level, form.exam_date).await?;
    Ok(Redirect::back().with("status", "Saved."))
}
